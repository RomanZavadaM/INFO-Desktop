# INFO Desktop v0.1.7

0.1.7의 새 기능: 콘솔에서 장치 키 경고와 갱신(`key status`, `key renew`), 읽기 전용 `diagnostics`와 `published`.

키는 등록 또는 마지막 갱신부터 30일 유효합니다. `key status`는 날짜와 남은 일수를 보여 주고 `key renew`는 아직 유효한 키를 갱신합니다. 만료 3일 전부터 서버에 접속하는 모든 명령에 경고가 붙습니다.

만료되었거나 폐기된 키는 갱신할 수 없습니다(HTTP 401). 서버에서 새 등록 파일을 만들어 창에서 가져오세요.

Windows에서 실제 서버로 확인: 읽기 명령, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. 미확인: `settings apply --yes`, `settings rollback --yes`, `themes save`, 3일 전 경고 자체, macOS, Linux.
