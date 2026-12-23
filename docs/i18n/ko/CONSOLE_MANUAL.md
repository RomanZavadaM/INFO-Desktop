# INFO Desktop 콘솔 모드: 설명서

상태: 안정 버전 0.1.10. 열린 창을 통한 모드와 단독 모드가 있습니다.

## 개요

`info-desktop-cli`는 대기열 표시, 경로 설명, 항목 생성·편집·게시, XLSX 설정과 주제 작업을 합니다. 키는 같은 보안 저장소에서 가져오며 출력되지 않습니다.

## 모드

- **열린 창을 통해:** 「이 창을 통한 콘솔 작업 허용」을 선택합니다. 로컬(127.0.0.1)과 일회용 비밀번호를 쓰며 키는 전달되지 않습니다.
- **단독:** 창이 기록한 연결 프로필(키 없음)과 운영체제의 키를 사용합니다.
- `--mode auto`(기본), `--mode app`, `--mode alone`; `--mode` 없이 `--profile`을 쓰면 단독입니다.

## 처음 실행

1. 앱 창에서 연결합니다(우리 서버는 VPN이 켜져 있어야 합니다).
2. 프로필은 창이 기록합니다. 수동: `profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`.
3. 확인: `info-desktop-cli status`.

## 명령

인수 없이 `info-desktop-cli`를 실행하면 전체 도움말이 나옵니다.

| 작업 | 명령 |
|---|---|
| 채널 목록 | `channels` |
| 서버 진단 보고서(읽기 전용) | `diagnostics` |
| 다른 플랫폼 상태(읽기 전용, 서버가 제공하는 경우) | `outputs` |
| 다른 플랫폼용 자료 텍스트 | `outputs render <id>` |
| 다른 플랫폼에 추가 게시 | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| 채널의 게시된 행(읽기 전용) | `published --channel CODE [--hours N]` |
| 키 유효 기간 | `key status`, `key renew` |
| 대기열 | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| 항목과 출처 | `queue show ID` |
| 이 채널에 있는 이유 | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| 항목 만들기 | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| 항목 편집 | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| 건너뛰기, 연기, 게시 | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| XLSX 설정 | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| 주제와 단어 | `themes list`, `themes test ...`, `themes save ...` |

## 장치 키 유효 기간

키는 등록 또는 마지막 갱신부터 30일 유효합니다. `key status`는 날짜와 남은 일수를 보여 주고 `key renew`는 아직 유효한 키를 갱신합니다. 만료 3일 전부터 서버에 접속하는 모든 명령에 경고가 붙습니다.

```
info-desktop-cli key status
info-desktop-cli key renew
```

만료되었거나 폐기된 키는 갱신할 수 없습니다(HTTP 401). 서버에서 새 등록 파일을 만들어 창에서 가져오세요.

## 설정 변경

`settings check`, 그다음 `settings probe`와 `settings probe-status`, 그다음 `settings apply`. `--yes`가 없으면 보여 주기만 하며 확인한 파일 그대로 적용됩니다. 되돌리기: `settings rollback --yes`. 게시는 확인이 필요 없습니다.

## 종료 코드

0 성공, 1 명령 오류, 2 잘못된 인수, 3 연결 또는 키 없음, 4 서버 거부.

## 확인한 내용

Windows에서 실제 서버로 확인: 읽기 명령, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. 미확인: `settings apply --yes`, `settings rollback --yes`, `themes save`, 3일 전 경고 자체, macOS, Linux.
