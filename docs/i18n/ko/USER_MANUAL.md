# INFO Desktop — 사용자 매뉴얼

1. Install INFO Desktop.
2. Select the interface language.
3. Import the administrator-provided registration file.
4. Activate the device once; the reusable secret is stored in the OS secure credential store.
5. Connect to the INFO server.
6. Select a channel and item from the editorial queue.
7. Review sources/media, edit title/text/channel and save.
8. Use skip/defer/create/publish only when the server grants the required scopes.

Manual create sends title, text, channel and optional source URL to the server and places the result into the normal editorial queue.

Desktop은 SQLite에 직접 접근하지 않고 SSH를 앱 프로토콜로 사용하지 않으며 재사용 기기 비밀키를 OS 보안 저장소에만 보관하고 서버 scope 권한을 사용합니다.

2026-10-20 INFO 20261020-2040 운영 검증에서 수동 기사 생성이 end-to-end로 확인되었습니다. 공개 Telegram SEND는 수행하지 않았습니다.

## 서버 설정(XLSX)
머리글의 "설정" 버튼: "현재 설정 내려받기"는 XLSX를 저장합니다. 편집한 파일은 "XLSX 파일 선택"으로 고르며 서버는 확인만 하고 요약을 보여줍니다. "확인된 파일 적용"은 확인 후 적용하고 "마지막 적용 되돌리기"는 이전 상태로 되돌립니다. `settings.read` 및 `settings.write` scope가 필요합니다(등록 시 발급). "48시간 내 변경 사항" 시험은 아직 서버에서 `info xlsx try-pending`로 실행합니다.

### 시험과 주제
"시험: 48시간 내 변경 사항"은 서버에서 계산(몇 분)을 시작하고 채널별 보고서를 보여줍니다. "주제" 탭: 주제를 선택하고 단어를 편집(`단어*` - 단어의 시작, `단어!` - 정확히 이 형태)한 뒤 예시 제목으로 확인하고 저장합니다. 되돌리기는 "설정"에 있습니다.

## 콘솔 모드

콘솔 모드(`info-desktop-cli`)는 창과 같은 일을 합니다: 대기열, 경로 설명, 항목 생성 및 편집, 게시, XLSX 설정과 주제. 열려 있는 창("이 창을 통해 콘솔이 동작하도록 허용" 체크박스)을 통하거나 독립적으로 동작합니다. 전체 설명서: [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## 장치 키 유효 기간

키는 30일 동안 유효합니다. 7일 이하가 남았을 때 연결하면 창이 자동으로 갱신합니다. 콘솔은 3일 전부터 경고합니다. `key status`로 남은 기간을 확인하고 `key renew`로 아직 유효한 키를 갱신합니다. 만료되면(HTTP 401) 새 등록 파일을 가져오세요.
