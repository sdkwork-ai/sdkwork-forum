# SDKWork Forum Backend SDK

Generated from `sdkwork-forum-backend-api`.

## Contract

- Surface: `backend-api`
- Prefix: `/backend/v3/api`
- Auth: SDKWork dual-token in explicit backend-admin contexts.
- Dependency SDKs: appbase backend, Drive backend, search backend, messaging backend.

## Composed Facade

`ForumBackendFacade` provides 30+ methods:
- Node CRUD, topic prefixes
- Topic CRUD + pin/feature/lock/move
- Moderation queue, cases, decisions
- Sanctions management
- Reputation rules, ledger
- Trust levels, badges
- Board/topic stats
- Search reindex
- Audit actions

## Generation

SDK output will be generated using the canonical SDKWork generator after route manifests and OpenAPI are reviewed.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=bdadf71c35dcd10f35726c39b987ac9b866f04e2855588c1d420c51bf6738e18 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Forum Backend API SDK |
| SDK family | `sdkwork-forum-backend-sdk` |
| SDK owner | `sdkwork-forum` |
| API authority | `sdkwork-forum-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `communication.nodes` | `list` | `GET /forum/nodes` | dual-token | `communication.nodes.list` | List forum nodes for administration. |
| `communication.nodes` | `create` | `POST /forum/nodes` | dual-token | `communication.nodes.create` | Create forum node. |
| `communication.nodes` | `update` | `PATCH /forum/nodes/{nodeId}` | dual-token | `communication.nodes.update` | Update forum node. |
| `communication.nodes` | `delete` | `DELETE /forum/nodes/{nodeId}` | dual-token | `communication.nodes.delete` | Delete forum node. |
| `communication.topicPrefixes` | `list` | `GET /forum/topic_prefixes` | dual-token | `communication.topicPrefixes.list` | List topic prefixes. |
| `communication.topicPrefixes` | `create` | `POST /forum/topic_prefixes` | dual-token | `communication.topicPrefixes.create` | Create topic prefix. |
| `communication.topics` | `list` | `GET /forum/topics` | dual-token | `communication.topics.list` | Search and list topics for operators. |
| `communication.topics` | `retrieve` | `GET /forum/topics/{topicId}` | dual-token | `communication.topics.retrieve` | Retrieve topic for operators. |
| `communication.topics` | `update` | `PATCH /forum/topics/{topicId}` | dual-token | `communication.topics.update` | Update topic as operator. |
| `communication.topics` | `delete` | `DELETE /forum/topics/{topicId}` | dual-token | `communication.topics.delete` | Delete topic as operator. |
| `communication.topics.pin` | `create` | `POST /forum/topics/{topicId}/pin` | dual-token | `communication.topics.pin.create` | Pin topic. |
| `communication.topics.pin` | `delete` | `DELETE /forum/topics/{topicId}/pin` | dual-token | `communication.topics.pin.delete` | Unpin topic. |
| `communication.topics.feature` | `create` | `POST /forum/topics/{topicId}/feature` | dual-token | `communication.topics.feature.create` | Feature topic. |
| `communication.topics.feature` | `delete` | `DELETE /forum/topics/{topicId}/feature` | dual-token | `communication.topics.feature.delete` | Remove topic feature. |
| `communication.topics.lock` | `create` | `POST /forum/topics/{topicId}/lock` | dual-token | `communication.topics.lock.create` | Lock topic replies. |
| `communication.topics.lock` | `delete` | `DELETE /forum/topics/{topicId}/lock` | dual-token | `communication.topics.lock.delete` | Unlock topic replies. |
| `communication.topics.move` | `create` | `POST /forum/topics/{topicId}/move` | dual-token | `communication.topics.move.create` | Move topic to another board. |
| `communication.moderation.queue` | `list` | `GET /forum/moderation/queue` | dual-token | `communication.moderation.queue.list` | List moderation queue items. |
| `communication.moderation.cases` | `list` | `GET /forum/moderation/cases` | dual-token | `communication.moderation.cases.list` | List moderation cases. |
| `communication.moderation.cases` | `create` | `POST /forum/moderation/cases` | dual-token | `communication.moderation.cases.create` | Create moderation case. |
| `communication.moderation.cases` | `retrieve` | `GET /forum/moderation/cases/{caseId}` | dual-token | `communication.moderation.cases.retrieve` | Retrieve moderation case. |
| `communication.moderation.cases.decisions` | `create` | `POST /forum/moderation/cases/{caseId}/decisions` | dual-token | `communication.moderation.cases.decisions.create` | Create moderation decision. |
| `communication.sanctions` | `list` | `GET /forum/sanctions` | dual-token | `communication.sanctions.list` | List sanctions. |
| `communication.sanctions` | `create` | `POST /forum/sanctions` | dual-token | `communication.sanctions.create` | Create sanction. |
| `communication.sanctions` | `update` | `PATCH /forum/sanctions/{sanctionId}` | dual-token | `communication.sanctions.update` | Update or lift sanction. |
| `communication.reputation.rules` | `list` | `GET /forum/reputation/rules` | dual-token | `communication.reputation.rules.list` | List reputation rules. |
| `communication.reputation.rules` | `create` | `POST /forum/reputation/rules` | dual-token | `communication.reputation.rules.create` | Create reputation rule. |
| `communication.reputation.ledger` | `list` | `GET /forum/reputation/ledger` | dual-token | `communication.reputation.ledger.list` | List reputation ledger entries. |
| `communication.trustLevels` | `list` | `GET /forum/trust_levels` | dual-token | `communication.trustLevels.list` | List trust levels. |
| `communication.trustLevels` | `create` | `POST /forum/trust_levels` | dual-token | `communication.trustLevels.create` | Create trust level. |
| `communication.badges` | `list` | `GET /forum/badges` | dual-token | `communication.badges.list` | List badges. |
| `communication.badges` | `create` | `POST /forum/badges` | dual-token | `communication.badges.create` | Create badge. |
| `communication.stats.boards` | `list` | `GET /forum/stats/boards` | dual-token | `communication.stats.boards.list` | List board statistics. |
| `communication.stats.topics` | `list` | `GET /forum/stats/topics` | dual-token | `communication.stats.topics.list` | List topic statistics. |
| `communication.search.reindex` | `create` | `POST /forum/search/reindex` | dual-token | `communication.search.reindex.create` | Rebuild search projection. |
| `communication.audit.actions` | `list` | `GET /forum/audit/actions` | dual-token | `communication.audit.actions.list` | List forum audit actions. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/forum-backend-sdk` | `npm install @sdkwork/forum-backend-sdk` | `sdkwork-forum-backend-sdk-typescript` | declared |
| Rust | `sdkwork-forum-backend-sdk` | `cargo add sdkwork-forum-backend-sdk` | `sdkwork-forum-backend-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | rust: sdkwork-iam-backend-sdk; typescript: @sdkwork/iam-backend-sdk |
| `../sdkwork-drive/sdks/sdkwork-drive-backend-sdk` | drive-backend-capability | `sdkwork-drive.backend` | `/backend/v3/api` | rust: sdkwork-drive-backend-sdk-generated; typescript: @sdkwork-internal/drive-backend-sdk-generated |
| `../sdkwork-search/sdks/sdkwork-search-backend-sdk` | search-backend-capability | `sdkwork-search-backend-api` | `/backend/v3/api` | typescript: @sdkwork/search-backend-sdk |
| `../sdkwork-messaging/sdks/sdkwork-messaging-backend-sdk` | messaging-backend-capability | `sdkwork-messaging-backend-api` | `/backend/v3/api` | typescript: @sdkwork/messaging-backend-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [forum-backend-sdk-integration/SKILL.md](skills/forum-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
