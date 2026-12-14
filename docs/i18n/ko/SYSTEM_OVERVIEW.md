# INFO Desktop — 시스템 개요

INFO Desktop은 INFO 호환 서버를 위한 별도의 편집 작업 환경입니다. 클라이언트는 화면, 언어, 미리보기, 허용된 작업을 맡고 서버는 데이터, 권한, 라우팅, 게시, 감사를 맡습니다. Desktop은 **두 번째 서버가 아닙니다**.

전송: `info-desktop-protocol/1`, 사설 CA의 TLS, 인증된 GET과 권한 있는 POST, 키는 보안 저장소. INFO 게이트웨이는 VPN 전용입니다.

콘솔과 창은 `src-tauri/core`를 공유합니다. 만료일(키 제외)은 `key.json`에 저장하고 갱신은 공통 전송 계층을 거칩니다.
