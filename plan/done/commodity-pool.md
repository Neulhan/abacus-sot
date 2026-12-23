# commodity-pool: 상품·lot 주석·가격 이력·prices 계열 명령

## 통과 수
- `compare/full/commodity-pool/` 40/40 (원본 `build/abacus` 로 기대 결과를 만들었다).
- `compare/cases/` 158/160. 실패 둘은 시작할 때부터 실패하던 `found-noargs`(D04), `register-multi_28`(register-cmd 작업)이고 내가 늘리거나 줄이지 않았다.
- 위 항목 밖에서 원본과 직접 비교한 것(약 250줄 명령, 모두 같음): prices/pricedb/pricemap 옵션 조합, `P` 줄 33가지 모양(오류 포함), 가격 경로가 얽힌 장부(동률 포함)의 `bal -V/-X/--now`, `-Q`/`--getquote`/`--price-db`.

## 한 일
- `pool.rs`: 가격 그래프(간선 순서·방향, 시각 필터, 가장 최근 가격), 특정 상품 경로 탐색(Boost 의 4-ary 힙·`max` 결합 Dijkstra 를 같은 동률 규칙으로 재현), `price_at`, `exchange`/`value_of`(= `amount_t::value`), `map_prices`, `all_prices`, `load_price_db`, `parse_price_line`(`P` 줄: 날짜·시각·기호·금액·식·같은 상품 오류), `print_map`(pricemap), 시세 스크립트 흉내(`prefetch_quotes`, 단건 `Warning`).
- `commodity.rs`: `commodity` 하위 항목 `alias/value/format/nomarket/default/note`, `D` 지시문, `annotation_matches`(= `find_annotation_fuzzy`).
- `cmd/prices.rs`: `prices`, `pricedb`/`pricesdb`, `pricemap`. 상품·가격 상품 쌍 묶음 순서, `--latest`, `--both-directions`, `-b/-e/--period`, 질의, `-M` 같은 기간 묶음, `-n`, `-s`, `--sort`, `--head/--tail`, `--format`/`--prices-format`/`--pricedb-format` 의 일부 식, `--date-format`, 0 금액 숨김.

## 다른 작업 파일을 건드린 곳 (가장 작게)
- `amount.rs`: `add_price` 가 `pool::note_edge` 를 부른다 (간선 순서·방향 기록). `find_or_create_annotated` 에 원본의 퍼지 맞춤(유일할 때만 재사용) 추가.
- `journal.rs`: `parse_price` 가 `pool::parse_price_line` 으로 넘긴다 (P 금액은 서식을 배우지 않는다).
- `directives.rs`: `commodity` 하위 줄과 `D` 줄이 `commodity.rs` 를 부른다. 하위 항목 오류는 그 하위 줄의 줄 번호로 쌓는다.
- `report.rs`: `market_value` 본문을 `pool::value_of` 호출로 바꿨다 (기존의 근사 탐색이 다단계 경로·`--now`·동률에서 어긋났다).
- `main.rs`: `--price-db`/`$HOME/.pricedb` 읽기, `-Q`/`--getquote`/`--price-exp` 설정, 명령 실행 전 `prefetch_quotes()`.

## 남은 것
- `prices -V/-X`: 원본은 `<Adjustment>`/`<Revalued>` 줄을 끼운다. 무시한다 (sot O06).
- `-Q` 와 값 환산을 함께 쓸 때 stderr 줄 수는 balance 쪽이 환산 함수를 부르는 횟수에 달렸다 (prefetch 한 줄은 맞다).
- `-b/-e` 오류의 `While parsing option '-b'` 는 긴 이름으로 써도 `-b` 로 낸다.
- 숫자만 있는 `D 1.000,00` 의 천 단위·쉼표 서식은 옮기지 못했다 (자릿수만).
- 시세 스크립트가 실제로 실행 가능하면 원본은 돌리지만 Rust 는 아무것도 안 한다.
- 다른 작업에서 본 것: `commodities` 명령(cmds.rs)이 선언만 된 상품을 낸다 (원본은 안 낸다). `bal --lots`, `print` 는 아직 안 됨. `lot` 금액의 `$` 자릿수(`@@ $333.33` → `$-333`)가 달라진다 (journal/xact 쪽).

## 틀렸다가 고친 판단
- journal 의 `P` 파서가 이미 맞다고 보고 시작했다. 원본은 P 금액을 `PARSE_NO_MIGRATE` 로 읽어 `GBP0.85` 로 찍고 뒤집은 가격이 자릿수를 유지하는데 기존 코드는 서식을 배워 `GBP 0.85`, `$ 1 EUR` 이 나왔다. 호출을 `pool` 로 넘겨 고쳤다.
- 기존 `market_value` 근사를 그대로 두려 했으나 비교하니 다단계·`--now`·동률에서 모두 달랐다. 그래프 탐색을 옮긴 뒤 같은 입력이 전부 맞는다.
- `--subtotal` 과 `--period` 를 따로 처리했다가 `-W -s` 에서 틀렸다. 원본은 기간 묶음을 먼저 하고 그 결과를 다시 계정별로 합친다.
- `commodity` 하위 오류의 줄 번호를 지시문 줄로 냈다가 하위 줄로 고쳤다. 하위 줄이 틀리면 그 뒤 하위 줄은 건너뛴다.
- 빈 값 가격(`$0`)이 보이는 줄로 나왔다 → 0 금액 숨김(D10) 적용. `scrub()` 만 쓸 때는 `$0`, `justify()` 를 거치면 `0`.
