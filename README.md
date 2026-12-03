# 삼성 사무실 실내기 2대용 ESP32 유선 게이트웨이

같은 F1/F2 통신선에 있는 삼성 시스템에어컨 실내기 두 대의 전원과 설정온도를 웹 또는 Home Assistant에서 개별 조작합니다. 화면의 전원·설정온도·실내온도는 실내기가 보낸 상태로 갱신됩니다. 기존 무선 리모컨을 병행할 수 있습니다. 건물이 정하는 냉방·난방 전환은 관리 화면에서 제외했습니다.

**현장 전제**는 한 지점에서 두 실내기의 상태 패킷을 모두 받을 수 있다는 것입니다. 사무실 모델과 배선 구성은 미확인입니다. 두 실내기가 독립된 버스라면 이 단일 버스 펌웨어로는 두 대를 함께 제어할 수 없습니다. 독립 통신선을 서로 묶지 마세요.

별도 어댑터 없이 설치할 때 필요한 [커넥터 품번·핀 배열·케이블 체결 방법](hardware/wiring.md)과 [전용 기판 설계·급전 조건](hardware/samsung-carrier.md)을 정리했습니다. LG Tiny를 재사용할 때의 배선도 함께 설명합니다.

## 천장에 올라가기 전

1. 기본 보드는 **M5Stack ATOM Lite + Atomic RS485 Base**입니다. 다른 보드라면 `board.yaml`의 보드명·핀과 송수신 방향 제어 방식을 실제 모듈에 맞추세요. 기본값은 자동 방향 전환형 모듈용 TX GPIO19, RX GPIO22, 9600 8E1입니다. [원본 하드웨어 안내](https://docs.samsung-hvac.aran.net.tr/wiki/Hardware-Installation/)
2. Python 3.12 가상환경에서 아래 명령을 실행합니다. `secrets.yaml`에 사무실 2.4 GHz Wi-Fi와 서로 다른 웹 관리자·복구 AP 암호를 지정합니다. API 키는 `openssl rand -base64 32`로 생성합니다. 같은 키로 암호화 OTA도 인증하므로 별도로 보관하세요. 두 주소는 탐색이 끝날 때까지 예시 파일의 미지정 값으로 둡니다.
3. 책상에서 USB로 탐색 프로필을 한 번 설치합니다. USB 데이터선을 빼고 별도 전원을 공급한 뒤 사무실 네트워크에서 웹 접속, 로그, **동일 프로필의 실제 OTA 재설치**까지 확인하세요. 주소를 모르는 상태에서도 이 시험은 가능합니다.

```sh
python3.12 -m venv .venv
. .venv/bin/activate
pip install -r requirements.txt
# 최초 한 번. rustup과 기본 stable Rust가 설치된 빌드 컴퓨터에서 실행한다.
cargo install espup --locked
espup install --targets esp32 --toolchain-version 1.97.0.0
. "$HOME/export-esp.sh"
cp secrets.example.yaml secrets.yaml
# secrets.yaml 편집 후 USB 포트를 선택
esphome run discovery.yaml
# 사무실 Wi-Fi를 통한 업데이트와 로그 확인
esphome run discovery.yaml --device office-hvac.local
```

보드에 맞는 탐색 프로필을 처음 USB로 설치하고 두 주소를 확인한 뒤 같은 행의 제어 프로필로 OTA합니다.

| 실제 하드웨어 | 최초 USB 설치 | 주소 확인 후 Wi-Fi 업데이트 |
| --- | --- | --- |
| ATOM Lite + 자동 방향 전환 RS-485 Base | `esphome run discovery.yaml` | `esphome run control.yaml --device office-hvac.local` |
| 전용 ESP32-WROOM-32E 4MB + GPIO21/23 송신 허가 회로 | `esphome run carrier-discovery.yaml` | `esphome run carrier-control.yaml --device office-hvac.local` |

직접 플래시할 파일이 필요하면 같은 프로필에 `esphome compile`을 사용합니다. 빌드 폴더 안 `build/firmware.factory.bin`은 첫 설치용 병합 이미지(플래시 시작 주소 `0x0`), `build/firmware.ota.bin`은 OTA용입니다. 이 파일에는 빌드 당시의 Wi-Fi·복구 설정과 인증 키가 포함됩니다. 본인 기기의 `secrets.yaml`과 함께 비공개로 보관하세요.

## 천장에서 확인할 것

- 두 실내기의 **전체 모델명과 단자 표기**를 기록합니다. 모델명은 프로젝트의 호환 목록과 대조할 수 있습니다. [모델 확인 도구](https://docs.samsung-hvac.aran.net.tr/wiki/model-checker/)
- 설비 담당자가 해당 실내기 설치도에서 F1/F2와 전원을 확인한 뒤 전원을 차단하고 배선합니다. 권장 Base 기준 **F1 → A, F2 → B**입니다. 전원은 보드에 맞는 별도 전원으로 공급할 수 있습니다. F3/F4 리모컨 단자, 전원 단자와 혼동하지 마세요. 유지보수를 쉽게 하려면 게이트웨이와 전원은 접근 가능한 점검구 쪽에 배치하세요.
- 설치 위치에서 웹과 OTA가 실제로 연결되는지 확인합니다. 같은 사무실에서도 금속 천장 안의 Wi-Fi 감쇠, 게스트 Wi-Fi의 단말 간 차단 때문에 책상 시험과 결과가 다를 수 있습니다.

## 바닥에서 통신 방식과 실내기 주소 설정

1. 같은 LAN에서 `http://office-hvac.local`에 접속합니다. 계정은 `admin`과 `secrets.yaml`의 웹 암호입니다. mDNS가 막히면 공유기의 DHCP 목록에서 IP를 확인해 사용하세요. Home Assistant 없이도 웹 화면을 쓸 수 있습니다.
2. **통신 방식**에서 `Auto`, `NASA`(신통신), `Non-NASA`(구통신)를 선택합니다. 선택은 플래시에 저장되고 게이트웨이가 재시작됩니다. 이 선택기는 탐색·제어 양쪽에서 사용할 수 있습니다. **통신 디코더**는 현재 선택되거나 감지된 디코더를 표시합니다. 실제 통신 성공은 수신 로그에서 확인합니다.
3. 탐색 프로필은 UART의 TX 핀을 할당하지 않고 소프트웨어 송신 경로도 차단합니다. 웹 로그 또는 `esphome logs discovery.yaml --device office-hvac.local`를 보면서 기존 리모컨으로 A의 설정온도만 바꿨다가 돌려놓고, B도 다른 시점에 반복합니다. 각 주소의 보고값이 두 번 모두 실제 조작을 따라가는지 확인하세요. 발견 순서대로 A/B를 정하면 다른 호실을 선택할 수 있습니다.
4. 확인한 두 주소를 `secrets.yaml`의 `indoor_a`, `indoor_b`에 **따옴표를 붙여** 적습니다. 신통신 예시는 `"20.00.00"`와 `"20.00.01"`, 구통신은 이 드라이버에서 실내기로 분류하는 `"00"`~`"03"` 중 두 개입니다. 프로필 검사는 중복, 실외기 주소, 서로 다른 통신 방식의 조합을 거부합니다. 두 번째 실내기 주소가 확인되지 않으면 탐색을 유지하세요. 9600에서 유효 프레임이 없고 해당 모델이 2400을 사용한다는 근거가 있으면 `board.yaml`을 수정하고 탐색 펌웨어를 OTA로 다시 올립니다.
5. `esphome run control.yaml --device office-hvac.local`로 제어 프로필을 설치합니다. **각 실내기의 전원 상태를 수신한 뒤** A·B의 전원과 설정온도를 개별 조작합니다. 구통신은 주소별 최근 30초 안에 받은 Cmd20 상태가 필요합니다. 한 대씩 설정온도를 1도 바꾸고 다른 실내기가 그대로인지 확인한 뒤, 무선 리모컨으로 되돌려 웹에 반영되는 것까지 확인하세요. 주소 탐색 성공만으로 명령 수락이 보장되지는 않습니다.

## 설치 후 원격 관리와 복구

| 작업 | 방법 |
| --- | --- |
| 상태 보기, 전원·온도 조작, 프로토콜 변경, 재시작 | 인증된 장치 웹 화면 또는 ESPHome 네이티브 API에 연결된 Home Assistant |
| 주소·핀·통신속도 변경, 펌웨어 갱신 | 설정 변경 후 동일한 노드 주소와 API 키로 암호화 OTA. 변경 전 설정과 키를 보관 |
| 다시 수신 전용으로 전환 | 같은 노드에 `discovery.yaml`을 OTA로 설치 |
| Wi-Fi 접속 실패 | 장치 근처에서 `Office HVAC Recovery` AP에 접속 후 기본 게이트웨이 `192.168.4.1` 사용. 기존 키로 `esphome run discovery.yaml --device 192.168.4.1` 실행 |
| 펌웨어가 반복 재부팅 | ESPHome safe mode의 최소 네트워크·OTA 경로로 정상 설정을 재설치. 동작 중에는 웹의 **OTA 복구 모드** 버튼으로도 진입 가능 |
| 사무실 밖에서 관리 | 사무실 LAN에 접속할 수 있는 VPN을 거쳐 장치 IP 사용. 웹 UI는 로컬 HTTP이며 장치를 인터넷에 포트 포워딩하지 않도록 구성 |

전원 상실, 두 무선 경로의 실패, OTA 키 분실 등은 물리 접근이 필요할 수 있습니다. 안전 모드는 자동으로 이전 버전으로 복귀하는 기능이 아닙니다. [ESPHome 안전 모드](https://esphome.io/components/safe_mode/) · [암호화 OTA와 키 관리](https://esphome.io/components/ota/esphome/)

## 코드와 검증

삼성 신·구통신의 수신 프레임 검사와 제어 패킷 인코딩은 [Rust 코드](rust/samsung-wire/src)에서 처리합니다. 네 가지 보드 프로필 모두 같은 Rust 코드를 ESP32용으로 컴파일해 펌웨어에 링크합니다. 두 실내기의 상태·재시도 큐와 Home Assistant 연동, Wi-Fi·웹·OTA는 기존 ESPHome/ESP-IDF 경로를 사용합니다. 빌드에는 rustup의 `cargo`, Xtensa 도구 체인 `esp`와 고정 버전의 ESPHome이 필요합니다. 천장에 설치한 보드의 OTA 절차는 동일합니다. [설계 근거](SOURCES.md#rust와-안정성) · [Espressif 도구 설치 안내](https://docs.espressif.com/projects/rust/book/getting-started/toolchain.html)

```sh
./tests/run.sh
python tests/test_profiles.py
esphome compile discovery.yaml
esphome compile control.yaml
```

호스트 테스트는 Rust 단위 테스트를 실행한 뒤 같은 라이브러리를 기존 C++ 패킷·큐 테스트에 링크합니다. 서로 다른 두 주소, 구통신에서 다른 실내기의 모드와 온도가 섞이지 않는지, 지연된 전송 허가와 재시도를 검사합니다. 설정 테스트는 탐색 프로필에서 TX와 장치 목록이 비어 있는지, 제어 주소와 전용 기판의 송신 허가 핀을 확인합니다. 실제 사무실 기종의 호환성, RF 도달거리와 무선 복구는 현장에서 확인해야 합니다.
