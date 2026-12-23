---
id: "S-convert"
종류: "스펙"
상태: "확정"
title: "convert"
applies_to: ["convert"]
checks: ["compare/full/convert"]
근거:
  - "./dev build/abacus -f j.dat convert FILE.csv ... 를 여러 입력으로 돌려 본 결과 (compare/full/convert 19개)"
  - "src/convert.cc, src/csv.cc"
기댄 것: []
---

- `convert FILE.csv` 는 첫 줄(`#` 줄은 건너뜀)을 열 이름으로 읽는다. 이름은 대소문자 무시, 부분 일치이고 위에서부터 첫 규칙을 쓴다: `^(aux[_ ]?date|posted( ?date)?)$` → 보조 날짜, `date`, `code`, `payee|desc(ription)?|title`, `credit|amount`, `debit`, `cost`, `total`, `note`, 나머지는 태그 이름. (`Amount Debit` 는 `amount` 에 먼저 걸려 credit 열이 된다.)
- 거래는 `*` 로 찍힌다. 첫 포스트는 계정 모름(→ `Expenses:Unknown`, `account … payee` 규칙이 있으면 그 계정, `--auto-match` 면 비슷한 지난 payee 의 계정), 둘째 포스트는 `--account`(기본 `Equity:Unknown`) 에 `-금액`.
- 금액 열은 장부의 금액 읽기와 같은 규칙으로 앞부분만 읽는다(`5-` → 5, `1e3` → `1e` 상품). 쉼표는 구분자라서 `1,5` 는 두 칸이다. 상품 없는 금액은 소수 뒤 0 이 줄어 찍힌다(`45.00` → `45`). 상품 있는 금액은 읽은 가장 자릿수에 맞춘다 — **출력은 파일을 다 읽은 뒤 한꺼번에** 하므로 뒤 줄의 자릿수가 앞 줄에도 적용된다.
- debit 열은 양수일 때만 부호를 뒤집는다. 한 줄에 금액이 둘이면 `Only one of credit, debit, or amount may have a value per transaction`.
- `cost` 열은 `@@` 총액. 금액과 상품이 같으면 버린다. 둘째 포스트의 금액은 **마지막으로 읽은 금액/cost 열**의 부호 반대다 (cost 가 있으면 cost 상품).
- `total` 열은 둘째 포스트의 `= 금액` 이 된다.
- 알려진 줄이 이미 장부에 `UUID` 태그로 있으면(UUID 열이 없으면 줄의 SHA-1) 건너뛴다. `--rich-data` 는 `CSV`, `Imported`(오늘, `--now`), `UUID` 태그를 붙인다.
- 날짜가 없으면 `CSV line is missing a date field`. 오류는 `While parsing file "<절대 경로>", line N:` / `While parsing CSV line:` / 줄 / 빈 줄 / `Error: …`. 경로가 들어가므로 임시 폴더에서 돌리는 비교 항목으로는 쓸 수 없다.
- 주의: 비교 스크립트(run.sh)는 환경 변수 `ABACUS` 에 실행 파일 경로를 넣는다. `-f` 없이 돌리면 원본이 그 실행 파일을 장부로 읽으려 한다 — 이런 항목은 만들지 않는다.
