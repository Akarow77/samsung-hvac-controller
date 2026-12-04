# 실내기와 ESP32 사이의 케이블

## 통신선과 접속 위치

**F1/F2 (COM1)**를 공유하는 실내기는 설치도가 허용하는 순서대로 잇고, 게이트웨이는 접근하기 쉬운 한 지점에서 기존 통신선에 병렬 분기한다. 전용 기판을 실내기에서 급전하는 경우 전원은 한 실내기에서만 받는다. [삼성 복수 실내기 배선도](https://s3.amazonaws.com/samsung-files/Tech_Files/Controls/Central%20Control/Installation%20Manuals/MIM-H04UN/MIM-H04UN_Inst%20User%20Manual_DB68-08425A-02_ENGLISH_200922.pdf#page=8)

**F3/F4 (COM2)**는 유선 리모컨 그룹을 구성하는 별도 통신선이다. 삼성 MWR-WG00JN 설치도는 실내기 사이의 F3/F4를 이어 리모컨 한 대로 조작하는 예를 보여준다. 각각 다른 실외기에 연결된 실내기를 묶는 예에서도 각 실외기의 F1/F2는 별도로 유지된다. 게이트웨이는 F1/F2에만 연결한다. F1/F2와 F3/F4를 서로 연결하거나, 독립된 F1/F2 버스를 하네스로 합치지 않는다. [삼성 유선 리모컨 설치도](https://s3.amazonaws.com/samsung-files/Tech_Files/Controls/Local%20Control/Installation%20Manuals/MWR-WG00JN/MWR-WG00JN_Install_DB68-08382A-02_200928_English.pdf#page=10)

## 전용 기판 쪽 부품과 핀 배열

| 위치 | 수량 | 부품 | 체결 방법 |
| --- | --- | --- | --- |
| PCB의 J1 | 1 | Phoenix Contact **1757268**, MSTBA 2,5/ 4-G-5,08 | 4극, 피치 5.08 mm, 측면 삽입형 수 헤더를 PCB에 관통 납땜한다. 부품면에 핀 1과 네 신호명을 인쇄한다. [헤더 도면·호환 플러그](https://www.phoenixcontact.com/en-us/products/pcb-header-mstba-25-4-g-508-1757268) |
| 케이블의 기판 쪽 끝 | 1 | Phoenix Contact **1757035**, MSTB 2,5/ 4-ST-5,08 | 4극 암 플러그. 각 심선을 나사 클램프로 조인 뒤 헤더에 끼운다. 케이스에 케이블 외피를 잡는 클램프를 둔다. [플러그 규격](https://www.phoenixcontact.com/ko-kr/products/mstb-25-4-st-508-1757035) |

| 실내기 A 단자와 하네스 라벨 | 전용 기판 J1 | 회로 연결 |
| --- | --- | --- |
| V1 | **1 · +12V IN** | 액세서리 전원 → 입력 보호 → 기판 내 3.3V 변환기 |
| V2 | **2 · 0V IN** | 같은 실내기의 전원 리턴 |
| F1 | **3 · RS-485 A** | 기존 F1에 분기 → 송수신기 A/Y |
| F2 | **4 · RS-485 B** | 기존 F2에 분기 → 송수신기 B/Z |

숫자는 우리 기판의 핀 번호다. 실내기에서는 덮개 안 배선도와 단자 인쇄를 기준으로 식별한다. 보는 방향에 따라 플러그의 좌우가 뒤집힌다. F3/F4 유선리모컨 단자는 이 하네스에서 사용하지 않는다. [프로젝트의 V1/V2·F1/F2 대응표](https://docs.samsung-hvac.aran.net.tr/wiki/Hardware-Installation/)

## 실내기 쪽 끝단

- **나사 단자대가 있는 모델**은 설치 설명서에 맞는 압착 단자와 토크로 체결한다. 예를 들어 원형 링을 지정한 모델은 나사 지름, 단자대 칸의 폭, 전선 굵기에 맞는 링을 압착해 고정한다. F1/F2에 기존 선이 있으면 모델이 허용한 복수 체결 방식이나 지정 분기점을 쓴다. 실내기 나사 한 곳에 임의로 두 선을 겹치지 않는다. 4Way AM048RN4DCH/AA에는 F1/F2, V1/V2, F3/F4가 표시된 예가 있다. [삼성 4Way 서비스 매뉴얼 153쪽](https://s3.amazonaws.com/samsung-files/Tech_Files/DVM/DVM%20S/Service%20Manuals/DVM%20S%20WF%204Way%20SERVICE%20MANUAL_AM%20RN4DCH_AA_AC-00211E_2_190702.pdf#page=153)
- **V1/V2가 없고 내부 소켓에서 급전하는 모델** 중에는 SUB PBA용 외장제어선 2번에서 12V를 공급하는 기종이 있다. 모델별 부품도에서 전원 커넥터 번호와 순정 하네스 품번을 확인한 뒤 해당 하네스를 쓴다. 통신 두 가닥은 모델에서 확인한 F1/F2로 간다. 현장 모델명이 없어 삼성 쪽 하네스 품번은 미정이다. [삼성의 SUB PBA 배선 예시 11쪽](https://s3.amazonaws.com/samsung-files/Tech_Files/Controls/Central%20Control/Installation%20Manuals/MIM-H04UN/MIM-H04UN_Inst%20User%20Manual_DB68-08425A-02_ENGLISH_200922.pdf#page=11)

삼성 `AM***RN4*CH***` 계열 설치서의 **통신 단자** 예시는 M3.5 나사, 0.8~1.2 N·m, 통신선 0.75~1.5 mm²다. 설치 모델이 확인되면 해당 설치서의 같은 항목과 대조해 실내기 끝단을 정한다. [삼성 설치서 15–17쪽](https://topservice.ps/wp-content/uploads/2022/01/WF4Way-InstallManual.pdf#page=15)

## 하네스 제작과 설치

1. **전체 모델명, 전장함 덮개 안쪽 배선도, 단자 글씨와 기존 전선이 함께 보이는 사진**을 확보한다. 단자에 맞는 전선 규격, 대기 중 급전, 액세서리에 남는 전류를 확인한다. 삼성 정품 키트 설명서는 4심 PVC 케이블의 예로 AWG22를 제시한다. 설치용 케이블은 해당 실내기의 허용 선경, 배선 길이와 전압 강하, 건물의 배선 요건을 함께 적용해 고른다. [삼성 키트 케이블 사양](https://s3.amazonaws.com/samsung-files/Tech_Files/Controls/Central%20Control/Installation%20Manuals/MIM-H04UN/MIM-H04UN_Inst%20User%20Manual_DB68-08425A-02_ENGLISH_200922.pdf#page=11)
2. 양끝을 V1·V2·F1·F2로 표시한다. **Phoenix 1757035 쪽**은 피복을 **7 mm** 벗겨 한 극에 한 가닥씩 넣고 나사를 **0.5 N·m**로 조인다. 실내기 쪽에서 사용할 토크는 해당 실내기 설명서를 따른다. 삼성 키트 설명서의 U형 단자와 PCB 나사 규격은 정품 키트 측 규격이다. 하네스를 양쪽 장비에서 분리한 상태로 네 가닥의 일대일 도통과 선 사이 단락 유무를 확인한다. [Phoenix 체결 사양](https://www.phoenixcontact.com/ko-kr/products/mstb-25-4-st-508-1757035)
3. 설비 담당자가 전원을 차단하고 무전압을 확인한 뒤 실내기 쪽을 체결한다. 기판 쪽은 케이블 외피를 고정하고 플러그를 꽂는다. [전원 예산과 벤치 시험](samsung-carrier.md#전원-예산과-설치-순서)을 통과한 수신 전용 기판으로 시작한다. 같은 선에서 제어 대상의 주소와 상태 보고를 확인한 뒤 OTA로 제어 프로필을 설치한다. 그룹 리모컨으로 상태가 동시에 바뀌면 개별 조작이나 설치 기록으로 주소를 확인한다.

## 여분 LG Tiny를 이용할 때

Tiny에서 **J1은 JST XH 3극, 2.50 mm 피치**다. 원 설계의 측면 헤더는 S3B-XH-A-1 형상이다. 케이블은 **XHP-3 하우징 1개와 SXH-001T-P0.6 암 압착 접점 2개**로 만든다. 짧은 내부 전원선에는 이 접점이 수용하는 AWG22 연선(피복 외경 0.9~1.9 mm)을 쓸 수 있다. 접점에 도체와 피복을 전용 공구로 압착해 하우징의 1번과 3번 자리에 걸릴 때까지 삽입한다. 더 굵은 현장선은 두 선경을 수용하는 중계 단자에서 짧은 내부선으로 바꾼다. [Tiny BOM](https://github.com/JanM321/esphome-lg-controller/blob/aee5c7bea7df53a032d7c349c7ba4cfcde843019/hardware-tiny/production/bom.csv#L6) · [JST XH 하우징·접점 규격](https://www.jst-mfg.com/product/pdf/eng/eXH.pdf)

| 삼성 쪽 | Tiny 구성에서의 목적지 |
| --- | --- |
| V1 (+12V) | Tiny **J1-3**, 보호 다이오드 D1 입력 |
| V2 (리턴) | Tiny **J1-1**, GND |
| F1, F2 | 별도 삼성용 RS-485 회로의 A, B |
| 연결선 없음 | Tiny **J1-2**는 기존 LG LIN 신호. 하우징 가운데 칸은 비운다. |

이 핀 배열은 Tiny 끝단에만 적용한다. 조립한 케이블의 V1이 Tiny의 D1 입력으로, V2가 GND로 가는지 무전원에서 도통을 확인한다. [Tiny 원본 넷리스트](https://github.com/JanM321/esphome-lg-controller/blob/aee5c7bea7df53a032d7c349c7ba4cfcde843019/hardware-tiny/production/netlist.ipc#L96-L98) · [추가할 송수신 회로의 GPIO 연결](samsung-carrier.md#회로와-펌웨어의-연결)
