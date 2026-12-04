# 구현 근거

| 조사한 공개 프로젝트 | 이번 구현에서의 용도 |
| --- | --- |
| [omerfaruk-aran/esphome_samsung_hvac_bus](https://github.com/omerfaruk-aran/esphome_samsung_hvac_bus/tree/53b0773ada2fa0d392003dd46d77a8d655deb4ad) | 실제 사용한 MIT 기반. lanwin의 프로젝트를 이어받았으며 NASA와 Non-NASA 디코더, 주소별 요청 병합, 수신 상태 반영과 테스트가 한 코드베이스에 있다. components/samsung_ac와 호스트 테스트 자료의 출처 |
| [Foxhill67/esphome_samsung_ac](https://github.com/Foxhill67/esphome_samsung_ac) | 사용자가 지정한 출발점. 포크 자체의 NASA 상태 전달 일부가 주석 처리되고 Non-NASA 송신 시 목표 주소 처리에 한계가 있다. 예제는 lanwin 저장소를 참조한다 |
| [DannyDeGaspari/Samsung-HVAC-buscontrol](https://github.com/DannyDeGaspari/Samsung-HVAC-buscontrol) | 구형 유선 프로토콜의 주소와 메시지에 관한 실측 기록. 접속 단자와 프로토콜 변형을 구분하는 참고자료 |
| [matthias882/some_esphome_components](https://github.com/matthias882/some_esphome_components) | 초기 구통신 ESPHome 구현. 원본 프로젝트가 밝힌 선행 작업 |
| [Beormund/esphome-samsung-nasa](https://github.com/Beormund/esphome-samsung-nasa) | NASA 히트펌프와 MIM 계열 제어보드용 ESPHome 구현. 온수·히트펌프 중심의 적용 범위 비교 |
| [paolostivanin/nasactl](https://github.com/paolostivanin/nasactl) | 삼성 NASA 전용 ESPHome 구현. 덕트형 에어컨 시험 이력이 있으며 구통신에는 별도 구현이 필요하다 |
| [pantherale0/pysamsungnasa](https://github.com/pantherale0/pysamsungnasa) | PC에서 NASA 프레임·장치 검색을 다루는 Python 구현 |
| [brazoayeye/esphome_samsung_ac](https://github.com/brazoayeye/esphome_samsung_ac) | 독립 구현과 포크의 계보 확인. 프로젝트가 Beormund로 이전했다고 안내한다 |

동일 계보의 단순 포크는 별도 드라이버로 합치지 않았다. 원본 라이선스와 저작권 고지는 [LICENSE](LICENSE)에 포함했다. 제품 연식으로 프로토콜을 고정하지 않는 이유는 [삼성전자서비스의 호환성 안내](https://www.samsungsvc.co.kr/solution/617924)에서 확인할 수 있다.

## Rust와 안정성

두 보드의 ESP32-WROOM 계열은 Xtensa다. [samsung-wire](rust/samsung-wire)는 ESP32에서 표준 라이브러리나 힙 할당 없이 동작한다. NASA의 길이·CRC·메시지 값, Non-NASA의 고정 프레임과 XOR 검사, 상태 보고(0x20), 제어(0xB0)·등록(0xD1) 바이트를 처리한다. 구통신에서는 실외기의 CmdC6을 받고 지연 시간을 반영해 송신 허가가 열리는 시점도 Rust에서 판단한다. 정상 송수신 경로가 C ABI로 이 코드를 직접 호출한다. 주소 매핑, 응답 대기, 등록·재시도와 UART는 C++에서 처리한다. ESPHome은 웹, OTA, 안전 모드를 제공하고 Python으로 빌드 설정을 검증하고 코드를 생성한다.

빌드 시 ESPHome이 Cargo 소스와 잠금 파일을 IDF 프로젝트에 복사한다. CMake가 Rust 정적 라이브러리를 빌드하고 최종 펌웨어에 링크한다. 호스트에서는 고정된 패킷을 재생해 인코딩 바이트와 상태를 검사한다. 실제 설치 검증은 수신 전용으로 실내기별 상태 보고와 실제 조작을 대조하는 단계에서 시작한다. [Espressif Rust Book](https://docs.espressif.com/projects/rust/book/) · [ESPHome OTA](https://esphome.io/components/ota/esphome/)
