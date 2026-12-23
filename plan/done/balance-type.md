# balance-type 완료 보고

## 통과 수
- `compare/full/balance-type/` 27/40, `compare/cases/` 158/160 (실패는 알려진 `found-noargs`, `register-multi_28`).

## 한 것
- `balance.rs`: 곱셈·나눗셈(`mul_amount`/`div_amount`, 원본 오류 문구), `value_with`, 상품 하나 뽑기 오류(`commodity_amount_checked`), fifo/lifo 정렬(`lot_order`), `average_lot_prices`, 열 너비 계산에서 ANSI 제거.
- `compare.rs`: `compare_keys` (키별로 앞에서부터, balance 키는 건너뜀, 내림차순 뒤집기).
- `cmd/stats.rs`: 전 출력 줄. 게시물은 필터 체인(`journal_posts` + `chain_post_handlers`)으로 받고, 그것이 아직 `아직 안 됨` 이면 `report::collect` 로 대신한다.
- `cmd/generate.rs`: mt19937 + Boost 정수/실수 분포 재현. 시드 1 의 첫 거래가 원본과 글자까지 같다(단위 시험). 거래마다 파싱 후 `print::run` 으로 출력.
- SoT: `sot/decisions/D15`.

## 남은 것 (모두 내 파일 밖 원인)
- `gen-*` 3개: `cmd::print` 가 아직 없다. print 가 되면 거래 단위 출력이 맞는지 확인해야 한다(특히 `--head` 를 print 쪽 옵션에서 빼고 넘기는 것).
- `bal-lots*`, `bal-lot-*`, `bal-avg-lot`: lot 옵션 처리는 필터 쪽(`filters-*`/commodity-pool) 일이다. `Balance::sorted`/`average_lot_prices`/`fifo_lot_prices` 는 준비돼 있다.
- `bal-sort-*`, `reg-sort-mixed`: `report.rs` 의 정렬이 아직 `compare_keys` 규칙(balance 키 건너뜀 등)을 쓰지 않는다. 정렬하는 쪽에서 `compare::compare_keys` 를 부르면 된다.
- `eval-balance-mulcomm`: Value 곱셈의 오류 문맥(`While multiplying ...`)은 value 작업 몫.
- `stats` 의 파일 목록은 게시물에 원본 경로(`ext.pos`)가 채워져야 정확하다. 지금은 비면 `-f` 로 준 파일을 쓴다.

## 틀렸다가 고친 판단
- 비교용 `b.dat` 를 균형이 안 맞게 써서 오류 경로에 임시 폴더 이름이 들어갔다 → 거래를 고쳤다.
- `generate` 비교 항목에 `-f` 가 없으면 Rust 가 실행 파일을 저널로 읽는다(D04) → `-f a.dat` 를 붙였다.
- `--head -1` 을 원본에 돌렸다가 끝나지 않아 중단했다(unsigned 로 돌아감).
