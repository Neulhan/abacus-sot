# PROGRESS

기준: 시작 때 compare/cases 159/160 (found-noargs 는 D01 로 제외, register-multi_28 실패), sot/cases 53/78.
지금: compare/cases 158/160, sot/cases 75/78 (남은 것: format-precmd, generate-seed, reg-sort-amount).
비교 항목은 compare/full/<명령>/<항목>/ 에 둔다. 작업용 스크립트는 `.scratch/` (커밋 안 함).
`./dev bash /work/.scratch/xxx_cases.sh` 꼴로 원본을 돌려 expected 를 만든다 (mk.sh, gen.sh).

## 명령 목록 (상태)
| 명령 | 상태 | 메모 |
|---|---|---|
| print (p) | 옮김 (compare/full/print 20/20) | `--generated`, `-V`, `-M/-D/--subtotal/--collapse/--depth`, `--anon`, `--pivot`, `--date/--account/--payee`, `--sort-xacts`. `apply tag` 로 붙은 태그 줄(`; :tag:`)도 찍음 |
| balance | 일부 | `-%/--percent`, `--pivot TAG`, `--actual/-L`, `-I`, `-n/--collapse`, `--prepend-format/width`, `-d` 의 계정 범위 옮김 (compare/full/balance 20개). 안 한 것: `--pivot` 금액 속성(주석 붙은 금액), `-% -E`, `--pivot-only`, `--account`, `-A`, `-t/-T` 식, `--by-payee`, `--anon`, `--total-data`, `--deviation`, 값 비교 오류의 `While converting` 문맥 줄 |
| 자동 거래 `=` | 옮김 (compare/full/balance/auto-xact*, csv/auto-xact-notes) | 조건(질의어 한 줄), 배수·식 금액, 태그 지연 적용, assert/check, 오류 문맥. 안 한 것: 계정 이름의 `$변수`·`%(…)`, 만든 뒤 균형 검증, `--strict` 의 태그 경고 줄 위치 |
| `-G/--gain` (bal, reg) | 옮김 (compare/full/balance/lot-gain) | 시세 환산 − 비용. bal 은 최신 시세, reg 는 게시물 날짜 + 재평가 행 |
| print -V/-M/-W/-D/--pivot | 옮김 (compare/full/print/rich) | -V 는 "Commodities revalued" 머리글만, 기간·--subtotal 은 `날짜 - 끝날짜` 머리글만, --pivot 은 게시물마다 머리글만 찍음 (임시 거래에 게시물이 없음) |
| `--group-by EXPR` (reg, bal) | 옮김 (compare/full/register/filters-payee-exchange) | 값 순서로 묶어 묶음마다 제목 + 따로 누계. `-V` 재평가 행의 묶음 배치와 `--group-by-cumulative` 는 안 함 |
| register -V/-X 환산 (재평가 행·<Adjustment>) | 옮김 (compare/full/register/filters-payee-exchange) | 재평가 행 날짜는 *환산된 총계에 든 상품*의 시세 변동일(그 상품의 시세와 그 상품으로 매겨진 시세)이고, 끝에서 오늘까지 한 번 더 본다. 환산 총계와 행 합계의 차이는 `<Adjustment>` 행으로 나온다. `-M` 은 기간 소계를 기간 끝 날로 환산 |
| bal `--unrealized` -V/-X | 옮김 (compare/full/balance/lot-gain) | (환산한 전체 값 − 각 게시물의 비용(없으면 금액)을 그 거래일 시세로 환산한 합)의 부호를 바꾼 금액이 `Equity:Unrealized Gains`(양수일 때) 또는 `Losses` 게시물로 들어감. `cleared` 의 빈 칸 처리와 `-S total` 정렬은 다름 |
| flat + depth, `bal -P` | 옮김 | --flat 에서 깊이로 잘려 자식 줄이 없는 계정은 하위 합계를 보임. 잔액에서 `--by-payee` 는 아무것도 안 찍음 |
| 로트 가격 매도의 손익 | 옮김 (compare/full/balance/lot-gain) | `{$150} @ $165` 매도가 손익만큼 빈 금액 게시물(`Income:Gains`)을 채우고 비용을 로트 기준으로 바꿈 |
| `Payee:` 태그 | 옮김 | 게시물 수취인이 됨 (register 열, `-S payee`, `--by-payee`, `payees`, `csv`) |
| cleared | 옮김 (compare/full/cleared 12개) | `-E` 의 0 금액 칸은 원본과 다름 |
| register | 일부 | `--average`(기간 묶음 없을 때), `--by-payee`, `--dow`, `--format` 글자, `--sort total`, `--head/--tail`(합집합·음수), `-d/--only`(누계 뒤 거름), `--sort-xacts`, `-X` 날짜별 환산 옮김 (compare/full/register 20개). 안 한 것: `-A` 와 두 상품 자동 균형 게시물 / `-M`, `--sort -amount` (상품이 섞이고 주석 붙은 금액이 있을 때 정렬 순서), `-t/-T` 식, `--pivot`, `--percent` |
| equity | 옮김 (compare/full/equity 17개) | 안 한 것: `--depth`, `-M` 같은 묶음 옵션 |
| csv | 옮김 (compare/full/csv 18개) | 사용자 지정 `--format` 은 쓰는 함수가 functions.rs 에 있는 것만 됨 |
| stats | 옮김 (compare/full/stats 18개) | `--verbose` 로그는 시간이 찍혀 재현 불가 (D04) |
| budget | 옮김 (compare/full/budget 20개) | 안 한 것: `--forecast`, `-E` 와 두 상품 0 칸, `budget --add-budget` 의 빈 예산 칸, 합성 거래에 질의가 계정 말고 걸릴 때 |
| tags | 옮김 (compare/full/tags 16개) | |
| xact / draft / entry | 옮김 (compare/full/xact 20개) | 금액 뒤 `@` 는 원본이 비정상 종료해서 항목 없음. 자동 거래는 장부를 읽을 때 적용됨 (`xact` 가 만드는 새 거래에는 적용 안 함) |
| 질의어 | 옮김 (compare/full/query 20개) | `(`, `&|!`, `@ # % =`, `expr`, 따옴표, `tag==값`. w/query-select 의 query.rs 를 옮김. `show/only/bold/for` 구역은 파서만 있고 명령에서 안 씀 |
| 지시어 | 옮김 (compare/full/directives 19개) | `apply account/tag/year/fixed`, `alias`, `bucket`, `check/assert`, `comment`, `C`, `D`, `N`, `--옵션` 줄 등. w/directives 의 directives.rs, timelog.rs 를 옮김 |
| timelog (`i`/`o`) / 시간 단위 | 옮김 (compare/full/timelog 20개) | 읽을 때 `90m`→`5400s`, balance/register/budget/cleared 에서만 `1.50h` 로 보임. `--time-colon` 지원. 안 한 것: 타임로그 `bal -E` 의 `0s` 줄. sot/facts/time-units.md |
| prices / pricedb / pricemap | 있음 | 확인 필요 |
| xml | 안 함 | 계정 id 가 원본 힙 주소라 글자 단위로 재현할 수 없음 |
| select | 옮김 (compare/full/select 20개) | w/query-select 의 select.rs 를 옮김. 열의 주 식별자는 식 텍스트에서 찾고 절 나누기는 손으로 짬. `collect total` 처럼 스스로 참조하는 식은 원본과 다름 |
| convert | 옮김 (compare/full/convert 19개) | CSV 읽기, `--invert/--auto-match/--account/--rich-data/--csv-separator`, `payee`/`alias`/`account … payee` 규칙, UUID 중복 건너뛰기. 오류 글자에 절대 경로가 들어가 비교 항목에는 못 넣음. sot/spec/convert.md |
| emacs / lisp | 안 함 | |
| format / period / query / template | 안 함 | 사전 명령 (sot/cases 의 cmd-format-precmd, cmd-period) |
| 식 함수 표 / post 범위 이름 | 옮김 (compare/full/eval 20개) | w/expr-functions 의 functions.rs, scope.rs 를 옮김 (round, truncated, format_date, to_*, tag/has_tag, cost 등). `--limit`·정렬·`--format` 에서 쓰임. 안 한 것: `--limit` 오류의 `While handling posting` 줄(절대 경로), `index`/`count`(보고서 누계), `%(xact)`, 계정 범위(AccountScope)·거래 범위(XactScope)는 어디에도 연결 안 함 |
| accounts, commodities, payees | 있음 | accounts 는 질의어 파서를 씀 |
| args, echo, eval, generate, parse, script, source, reload | 있음 | generate-seed 는 난수 재현 문제 |

## 이번 세션 (분기 w/amount, w/times, w/value 는 보고 가져온 것 없음)
- 기준: compare/cases 158/160, sot/cases 74/78. 끝났을 때도 같다 (회귀 없음). compare/full 23묶음 전부 통과.
- 찾은 방법: 풍부한 장부(`.scratch/b.dat`, `c.dat`, `d.dat`)를 만들어 원본과 Rust 를 같은 명령줄로 돌려 다른 곳만 보는 스크립트(`.scratch/diffcmds.sh`)로 훑음. 다른 곳이 많을수록 공통 원인이 하나일 때가 많았다 (자동 거래 미적용, 손익 게시물, Payee 태그).
- w/value 는 값 비교의 오류 문맥 줄(`While converting …`)을 원본대로 옮긴 브랜치다. 드문 경로라 옮기지 않았다. w/times, w/amount 는 main 에 이미 큰 부분이 들어 있어 따로 옮길 것이 안 보였다 (기간 식 38가지 비교 전부 같음).
- 아직 다른 것 (퍼즈로 본 것): `--anon`(원본이 무작위 해시), `tags -v`(시간이 찍힘), `select … group by`, `args`/`parse`/`format`/`template`(힙 주소), `-A` 와 갈라진 게시물.

## 최근 갱신
- period, emacs/lisp, bal --related, 옵션 이름 식별자(`date` 포함), 계정 범위 `date`(가족 최신 거래일) 정렬 지원.
- 남은 차이(퍼즈): `bal -n/--collapse`, `--average`, `--display amount>5`, `--anon`, `--by-payee`, `--total-data`, `--percent`.
- 미이식: `format`/`template`/`parse`(힙 주소 출력, 재현 불가), `xml`(동일), `generate --seed`.
- 알려진 실패: sot/cases reg-sort-amount, cmd-generate-seed, cmd-format-precmd; compare/cases register-multi_28.
