# 장치 등록

`info-desktop-registration/1`

Desktop을 설치하고 등록 파일을 가져와 장치를 활성화한 뒤 사용합니다. 파일에는 서버, 포트, 일회용 ID와 토큰, 만료 시각, 공개 CA가 들어 있습니다.

등록 후 서버는 `device_id`와 `device_secret`을 돌려줍니다. 비밀은 보안 저장소에만 두고 서버는 해시를 보관합니다.

장치 키는 30일 유효합니다. `POST /api/info-desktop-registration/v1/rotate`로 새 키를 받고 이전 키는 잠시(60분) 동작합니다. 만료되거나 폐기된 키는 거부됩니다(401).
