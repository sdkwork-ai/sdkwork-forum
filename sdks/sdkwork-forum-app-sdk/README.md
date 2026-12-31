# SDKWork Forum App SDK

Generated from `sdkwork-forum-app-api`.

## Contract

- Surface: `app-api`
- Prefix: `/app/v3/api`
- Auth: SDKWork dual-token through the application global TokenManager.
- Dependency SDKs: appbase app, Drive app, search app, messaging app.

## Composed Facade

`ForumAppFacade` provides 22 methods:
- Node tree listing
- Topic CRUD + revisions
- Reply CRUD + revisions
- Accepted reply (Q&A)
- Poll votes, reactions, votes
- Bookmarks, read state
- Reports, feed, search

## Generation

SDK output will be generated using the canonical SDKWork generator after OpenAPI review.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=64799009edbd839fbab5e285573fd35b2e7cab40bb4d06ac7554126596cf4325 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Forum App API SDK |
| SDK family | `sdkwork-forum-app-sdk` |
| SDK owner | `sdkwork-forum` |
| API authority | `sdkwork-forum-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `communication.nodes.tree` | `list` | `GET /forum/nodes/tree` | dual-token | `communication.nodes.tree.list` | List forum node tree. |
| `communication.topics` | `list` | `GET /forum/boards/{boardId}/topics` | dual-token | `communication.topics.list` | List topics in a board. |
| `communication.topics` | `create` | `POST /forum/topics` | dual-token | `communication.topics.create` | Create topic. |
| `communication.topics` | `retrieve` | `GET /forum/topics/{topicId}` | dual-token | `communication.topics.retrieve` | Retrieve topic. |
| `communication.topics` | `update` | `PATCH /forum/topics/{topicId}` | dual-token | `communication.topics.update` | Update topic. |
| `communication.topics` | `delete` | `DELETE /forum/topics/{topicId}` | dual-token | `communication.topics.delete` | Delete topic. |
| `communication.topics.replies` | `list` | `GET /forum/topics/{topicId}/replies` | dual-token | `communication.topics.replies.list` | List replies for a topic. |
| `communication.topics.replies` | `create` | `POST /forum/topics/{topicId}/replies` | dual-token | `communication.topics.replies.create` | Create reply. |
| `communication.replies` | `update` | `PATCH /forum/replies/{replyId}` | dual-token | `communication.replies.update` | Update reply. |
| `communication.replies` | `delete` | `DELETE /forum/replies/{replyId}` | dual-token | `communication.replies.delete` | Delete reply. |
| `communication.topics.revisions` | `list` | `GET /forum/topics/{topicId}/revisions` | dual-token | `communication.topics.revisions.list` | List topic revisions. |
| `communication.replies.revisions` | `list` | `GET /forum/replies/{replyId}/revisions` | dual-token | `communication.replies.revisions.list` | List reply revisions. |
| `communication.questions.acceptedReply` | `update` | `PUT /forum/questions/{topicId}/accepted_reply` | dual-token | `communication.questions.acceptedReply.update` | Accept a reply for a question topic. |
| `communication.questions.acceptedReply` | `delete` | `DELETE /forum/questions/{topicId}/accepted_reply` | dual-token | `communication.questions.acceptedReply.delete` | Clear accepted reply for a question topic. |
| `communication.polls.votes` | `create` | `POST /forum/polls/{pollId}/votes` | dual-token | `communication.polls.votes.create` | Vote in a poll. |
| `communication.reactions` | `create` | `POST /forum/reactions` | dual-token | `communication.reactions.create` | Create or replace a reaction. |
| `communication.votes` | `create` | `POST /forum/votes` | dual-token | `communication.votes.create` | Create or replace a vote. |
| `communication.bookmarks` | `create` | `POST /forum/bookmarks` | dual-token | `communication.bookmarks.create` | Create or update a bookmark. |
| `communication.readState.topics` | `update` | `PATCH /forum/read_state/topics/{topicId}` | dual-token | `communication.readState.topics.update` | Mark topic read state. |
| `communication.reports` | `create` | `POST /forum/reports` | dual-token | `communication.reports.create` | Create a report. |
| `communication.feed` | `list` | `GET /forum/feed` | dual-token | `communication.feed.list` | List personalized forum feed. |
| `communication.search` | `list` | `GET /forum/search` | dual-token | `communication.search.list` | Search forum content. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/forum-app-sdk` | `npm install @sdkwork/forum-app-sdk` | `sdkwork-forum-app-sdk-typescript` | declared |
| Rust | `sdkwork-forum-app-sdk` | `cargo add sdkwork-forum-app-sdk` | `sdkwork-forum-app-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-app-capability | `sdkwork-iam-app-api` | `/app/v3/api` | rust: sdkwork-iam-app-sdk; typescript: @sdkwork/iam-app-sdk |
| `../sdkwork-drive/sdks/sdkwork-drive-app-sdk` | drive-app-capability | `sdkwork-drive.app` | `/app/v3/api` | rust: sdkwork-drive-app-sdk-generated; typescript: @sdkwork-internal/drive-app-sdk-generated |
| `../sdkwork-search/sdks/sdkwork-search-app-sdk` | search-app-capability | `sdkwork-search-app-api` | `/app/v3/api` | typescript: @sdkwork/search-app-sdk |
| `../sdkwork-messaging/sdks/sdkwork-messaging-app-sdk` | messaging-app-capability | `sdkwork-messaging-app-api` | `/app/v3/api` | typescript: @sdkwork/messaging-app-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [forum-app-sdk-integration/SKILL.md](skills/forum-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
