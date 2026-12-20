use axum::http::HeaderMap;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessClaims {
    pub tenant_id: i64,
    pub organization_id: i64,
    pub user_id: i64,
}

pub fn parse_access_token_header(headers: &HeaderMap) -> Option<AccessClaims> {
    let raw = headers
        .get("access-token")
        .or_else(|| headers.get("Access-Token"))
        .and_then(|value| value.to_str().ok())?;

    parse_access_token(raw)
}

pub fn parse_access_token(raw: &str) -> Option<AccessClaims> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.contains('=') && !trimmed.contains('.') {
        return parse_kv_access_token(trimmed);
    }

    parse_jwt_access_token(trimmed)
}

fn parse_kv_access_token(raw: &str) -> Option<AccessClaims> {
    let mut tenant_id = None;
    let mut organization_id = None;
    let mut user_id = None;

    for segment in raw.split(';') {
        let mut parts = segment.splitn(2, '=');
        let key = parts.next()?.trim();
        let value = parts.next()?.trim();
        match key {
            "tenant_id" => tenant_id = value.parse().ok(),
            "organization_id" => {
                let Some(scope) = parse_organization_scope(value) else {
                    return None;
                };
                organization_id = Some(scope);
            }
            "user_id" | "sub" => user_id = value.parse().ok(),
            _ => {}
        }
    }

    Some(AccessClaims {
        tenant_id: tenant_id?,
        organization_id: organization_id.unwrap_or(0),
        user_id: user_id?,
    })
}

fn parse_jwt_access_token(raw: &str) -> Option<AccessClaims> {
    let payload = raw.split('.').nth(1)?;
    let decoded = base64_decode(payload)?;
    let claims: Value = serde_json::from_slice(&decoded).ok()?;

    let tenant_id = claim_i64(&claims, &["tenant_id", "tenantId"])?;
    let organization_id = match claim_organization_scope_id(
        &claims,
        &["organization_id", "organizationId"],
    ) {
        Ok(Some(scope)) => scope,
        Ok(None) => 0,
        Err(()) => return None,
    };
    let user_id = claim_i64(&claims, &["user_id", "userId", "sub"])?;

    Some(AccessClaims {
        tenant_id,
        organization_id,
        user_id,
    })
}

fn claim_i64(value: &Value, keys: &[&str]) -> Option<i64> {
    for key in keys {
        if let Some(number) = value.get(*key).and_then(Value::as_i64) {
            return Some(number);
        }
        if let Some(text) = value.get(*key).and_then(Value::as_i64) {
            return Some(text);
        }
        if let Some(text) = value.get(*key).and_then(Value::as_str) {
            if let Ok(number) = text.parse::<i64>() {
                return Some(number);
            }
        }
    }
    None
}

/// Organization claims may carry the string-plane IAM subject
/// (`iamorg-<uuid>`). Project it onto the numeric forum scope instead of
/// dropping it to the tenant sentinel `0`.
fn parse_organization_scope(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(parsed) = trimmed.parse::<i64>() {
        return (parsed >= 0).then_some(parsed);
    }
    sdkwork_utils_rust::organization_scope_id(Some(trimmed))
        .and_then(|value| i64::try_from(value).ok())
}

fn claim_organization_scope_id(value: &Value, keys: &[&str]) -> Result<Option<i64>, ()> {
    for key in keys {
        let Some(raw) = value.get(*key) else {
            continue;
        };
        if let Some(number) = raw.as_i64() {
            if number >= 0 {
                return Ok(Some(number));
            }
            return Err(());
        }
        if let Some(text) = raw.as_str() {
            if text.trim().is_empty() {
                continue;
            }
            return parse_organization_scope(text).map(Some).ok_or(());
        }
        return Err(());
    }
    Ok(None)
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let normalized: String = input
        .chars()
        .map(|ch| match ch {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    let padding = (4 - normalized.len() % 4) % 4;
    let padded = format!("{normalized}{}", "=".repeat(padding));
    base64::Engine::decode(&base64::engine::general_purpose::STANDARD, padded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_kv_access_token_values() {
        let claims =
            parse_access_token("tenant_id=100001;organization_id=0;user_id=1;session_id=abc")
                .expect("claims");
        assert_eq!(claims.tenant_id, 100_001);
        assert_eq!(claims.organization_id, 0);
        assert_eq!(claims.user_id, 1);
    }

    #[test]
    fn string_plane_organization_claims_project_to_the_numeric_scope() {
        let organization = "iamorg-500e6f87-aca2-4731-b4e3-087f9ecb0249";
        assert_eq!(parse_organization_scope(organization), Some(2904049576270590581));
        assert_eq!(parse_organization_scope("0"), Some(0));
        assert_eq!(parse_organization_scope("200001"), Some(200001));
        let claims =
            parse_access_token(&format!("tenant_id=100001;organization_id={organization};user_id=1"))
                .expect("claims");
        assert_eq!(claims.organization_id, 2904049576270590581);
    }

    #[test]
    fn invalid_organization_claim_is_rejected_instead_of_falling_back_to_zero() {
        assert_eq!(
            parse_access_token("tenant_id=100001;organization_id=-1;user_id=1"),
            None
        );
        // A missing organization claim is the legitimate tenant-level sentinel.
        let claims = parse_access_token("tenant_id=100001;user_id=1").expect("tenant claims");
        assert_eq!(claims.organization_id, 0);
    }
}
