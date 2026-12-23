# 카드로 만들지 않은 후보와 이유

카드 수: 확정 결정 14 (D01–D14) + 열린 결정 5 (O01–O05) = 19장. 그 밖에 지도 1(`map.md`), 검증 기준 1(`checks.md`), 비교 항목 78개(`cases/`).

| 후보 | 버린 이유 |
|---|---|
| `register` 기본 날짜 서식 `24-Jan-01`, 기본 열 너비 80 | 원본을 한 번 돌리면 보임 (카드 기준 위반). 비교 항목이 이미 지킨다 |
| `balance` 합계줄 `----` 20칸, 들여쓰기 | 같은 이유. `src/report.cc` 와 S balance-* 가 보임 |
| 기준 세션 목록의 "서식 오류 문맥 순서", "구문 오류 EOF 캐럿 없음" | D13 에 합쳐 한 장으로 (결정 하나에 카드 하나 원칙의 예외가 아니라 같은 결정) |
| "알 수 없는 명령은 저널 읽은 뒤 거부", "구문 오류가 있어도 계속 진행 안 함" | D02, D03 으로 승격됨 |
| `-X` 에서 풀을 빌린 채 곱하면 RefCell 패닉 | 원본의 동작이 아니라 Rust 구현 함정. 원본 근거 없음 → D09 에 한 줄 메모만 |
| "환경 변수 ABACUS 가 -f 와 함께 쓰인다는 착각" | D04 로 승격 |
| `--tree`, `--used`, `--percentage` 가 옵션이라는 착각 | D14 에 통합. 단 `--percent`(`bal --percent`)는 **존재**하며(`bal-percent-multi`: 여러 상품이면 `Cannot convert a balance with multiple commodities to an amount`) 별도 카드 없이 비교 항목만 둠 |
| 정규식 괄호 오류 문구 `Missing ')'` | D06 에 통합 |
| `--help` 가 `man` 을 실행 | O05 에 통합 (환경 의존) |
| `--version` 배너 글자 | 한 번 실행하면 보임. D14 evidence 에 포함 |
| Python 연동 / GPG | 범위 밖. `--python` 은 Illegal option (D14) |
| `~/.abacusrc` 와 ABACUS_INIT 가 옵션 파일로 읽힘 | 확인은 했으나 비교 항목이 없고 D04 에 한 줄로만 둠 |
| 장부 지시어 하나하나(`account`, `alias`, `commodity`, `payee`, `define`, `Y`) | 문서·소스에 있고 `directives-mix` 가 한 번에 확인. 이상한 점 못 찾음 |
| `eval` 함수 목록(`abs`, `strip`, `round` …) | 소스 `src/report.cc:1933-2146` 에 열거됨. 이상한 점은 D05 만 |
| `generate` 출력 모양 | O01 (난수 재현 문제만 카드) |
| 통계의 `Days since last post` 같은 시간 의존 | `--now` 를 따라 결정적임 → O03 에 한 줄 |
| `Pay ; memo` 가 수취인 전체 | O03 에 메모로 합침 (비교 항목 `payee-semicolon`) |
