# balance-type 완료 보고

## 통과 수
- `compare/full/balance-type/` 40/40, `compare/cases/` 158/160 (실패는 알려진 `found-noargs`, `register-multi_28`).

## 한 것
- `balance.rs`: 곱셈·나눗셈(`mul_amount`/`div_amount`, 원본 오류 문구), `value_with`, 상품 하나 뽑기 오류(`commodity_amount_checked`), fifo/lifo 정렬(`lot_order`), `average_lot_prices`, 열 너비 계산에서 ANSI 제거.
- `compare.rs`: `lt_gt`(키 하나의 `<`·`>`)와 `compare_keys`. balance 키는 건너뛰고, 다른 상품 금액은 `<`·`>` 모두 상품 순서, 내림차순은 뒤집는다.
- `cmd/stats.rs`: 전 출력 줄. 게시물은 필터 체인으로 받고, 아직 `아직 안 됨` 이면 `report::collect` 로 대신한다.
- `cmd/generate.rs`: mt19937 + Boost 분포 재현(시드 1 첫 거래 글이 원본과 같다). 거래마다 파싱 후 `print::run`.
- SoT: `sot/decisions/D15`.

## 2차에 고친 것 (남의 파일을 가장 작게 고침)
- `report.rs`: `lot_keep`/`value_of_post_with` 추가. `--lots`/`--lot-*` 가 주석을 남기고, `@` 비용 게시물은 계산된 lot 주석(단가·거래 날짜)을 가진다. `sort_lt` 의 비교는 `compare::lt_gt` 로 통일.
- `cmd/balance.rs`: 합계는 주석을 모두 남겨 쌓고, 출력할 때 average/fifo/lifo 를 적용한 뒤 `strip_with`. 여러 줄 금액은 가장 넓은 줄에 맞춘다(`print_fit`).
- `cmds.rs` `finish_register`: 정렬 키가 주석 있는 금액을 보고, 비교는 `sort_keys_lt`.
- `value.rs`: Balance*Amount 에서 단일 금액은 단순화 뒤 곱, 다중 상품은 `While multiplying ...` 문맥이 붙은 오류.

3차: `generate` 가 `cmd::print` 를 기다리지 않도록 `generate.rs` 안에 거래 출력기(print.cc `print_xact` 의 생성기에 필요한 부분)를 넣었다. 원본과 다른 시드 16개(`--head 40`)도 글자까지 같다. `journal.rs` 의 `PostExt`/`XactExt` 에 `calculated`, `cost_in_full`, `note_on_next_line` 을 더하고 파서가 채운다. print 작업이 끝나면 이 출력기를 `print::run` 으로 바꿔도 된다.

## 남은 것
- `stats` 의 파일 목록은 게시물에 원본 경로(`ext.pos`)가 채워져야 정확하다. 지금은 비면 `-f` 로 준 파일을 쓴다.

## 틀렸다가 고친 판단
- 비교용 `b.dat` 를 균형이 안 맞게 써서 오류 경로에 임시 폴더 이름이 들어갔다 → 거래를 고쳤다.
- `generate` 비교 항목에 `-f` 가 없으면 Rust 가 실행 파일을 저널로 읽는다(D04) → `-f a.dat` 를 붙였다.
- `--head -1` 을 원본에 돌렸다가 끝나지 않아 중단했다(unsigned 로 돌아감).
- 정렬이 어긋나는 것을 처음엔 `<`/`>` 비대칭 탓으로 봤으나, 실제 원인은 원본에서 `@` 비용 게시물이 lot 주석을 달아 계정 금액이 balance 가 되고 비교에서 건너뛰어지는 것이었다.
