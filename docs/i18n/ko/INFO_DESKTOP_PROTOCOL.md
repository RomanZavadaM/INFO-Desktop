# INFO Desktop 프로토콜

**Identifier:** `info-desktop-protocol/1`

Base path: `/api/info-desktop/v1`.

Read operations: handshake, status, channels, paginated queue, item detail and authenticated media preview.

Scoped write operations: save/edit, skip, defer, manual create and publish. Access is controlled server-side through scopes such as `item.write`, `item.create` and `publish.write`.

Queue data is a prepared editorial view; clicks must not trigger heavy routing/quality recomputation. Desktop never writes directly to the database.

Credentials are device secrets and must not be committed to Git or packaged into releases. Unknown fields are ignored; incompatible protocol identifiers are rejected.

- `GET /queue/{id}/why?channel=&scope=` - 이벤트에 대한 채널 결정을 설명합니다(scope `item.read`, 읽기 전용): `channels`(코드, 모드, ok, 이유)와 `rules`(선택한 채널의 XLSX 조건 트리)
- `GET /diagnostics` - 서버의 별도 서비스가 만드는 진단 보고서(scope `queue.read`, 읽기 전용). 보고서가 없으면 `available=false`
- `GET /published?channel=&hours=&limit=&offset=` - 채널의 최근 게시된 큐 행(scope `queue.read`, 읽기 전용): Telegram 메시지 번호, 상태, 시간, 제목, 본문. 채널 내보내기와 대조용

- XLSX 설정(scope `settings.read`, `settings.write`): `GET /settings/status`, `GET /settings/xlsx`, `POST /settings/xlsx/check`, `POST /settings/xlsx/apply`, `POST /settings/xlsx/rollback` - 내보내기, 적용 없이 확인, 한 단계 되돌리기가 있는 적용; Telegram 봇 및 `info menu`와 같은 형식과 규칙.

- 시험: `POST /settings/probe`(202), `GET /settings/probe`(상태 `none|queued|running|done|error` 및 보고서 텍스트). 주제: `GET /themes`, `POST /themes/test` `{words,text}`, `POST /themes/save` `{topic,words}`(이전 상태는 되돌리기용으로 보관).

- `GET /outputs` - 다른 플랫폼에 게시하는 서비스의 상태(scope `queue.read`, 읽기 전용).
- `POST /outputs/render` `{item_id, draft_text?}` (scope `item.read`) - 항목에서 플랫폼용 본문 생성: `{text, limit}`; 아무것도 저장하지 않습니다.
- `POST /outputs/publish` `{platform, id, channel, text, item_id?, title?}` (scope `publish.write`) - 플랫폼 서비스의 대기열에 게시물 추가: `{ok, state}`; 같은 `id`를 다시 보내도 추가되지 않습니다. handshake에 `outputs.publish`가 있을 때만 사용할 수 있으며 항목의 Telegram 상태는 바뀌지 않습니다.
