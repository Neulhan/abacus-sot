# PROGRESS

기준: 시작 때 compare/cases 158/160 (found-noargs 는 D01 로 제외, register-multi_28 실패), sot/cases 53/78.
비교 항목은 compare/full/<명령>/<항목>/ 에 둔다. 작업용 스크립트는 `.scratch/` (커밋 안 함).

## 명령 목록 (상태)
| 명령 | 상태 | 메모 |
|---|---|---|
| print (p) | 옮김 (compare/full/print 20/20) | `--generated`, `-V`, `-M/-D/--subtotal/--collapse/--depth`, `--anon`, `--pivot`, `--date/--account/--payee`, `--sort-xacts`, `expr` 질의는 안 옮김 |
| balance | 일부 | `-%/--percent`, `--pivot TAG` 옮김 (compare/full/balance 14개). 안 한 것: `--pivot` 금액 속성(주석 붙은 금액), `-% -E`, `--pivot-only`, `--account` |
| cleared | 옮김 (compare/full/cleared 12개) | `-E` 의 0 금액 칸은 원본과 다름 |
| register | 일부 | `--average`(기간 묶음 없을 때), `--by-payee`, `--dow`, `--format` 글자(`%d` 출력 형식, `%S %b %e`), `--sort total` 옮김 (compare/full/register 19개). 안 한 것: `--gain`, `-A` 와 두 상품 자동 균형 게시물 / `-M`, `--sort -amount` (주석 붙은 상품 비교), `register-multi_28`(-X 환산) |
| equity | 옮김 (compare/full/equity 17개) | 안 한 것: `--depth`, `-M` 같은 묶음 옵션 |
| csv | 옮김 (compare/full/csv 18개) | 사용자 지정 `--format` 은 쓰는 함수가 functions.rs 에 있는 것(quoted, join, commodity, scrub, quantity)만 됨 |
| stats | 일부 | 확인 필요 |
| budget | 옮김 (compare/full/budget 20개) | `budget`, `bal --budget/--add-budget/--unbudgeted`, `reg --budget`. 안 한 것: `--forecast`, `-E` 와 두 상품 0 칸, `budget --add-budget` 의 빈 예산 칸(VOID), 합성 거래에 질의가 계정 말고 걸릴 때 |
| tags | 옮김 (compare/full/tags 16개) | |
| prices / pricedb / pricemap | 있음 | 확인 필요 |
| xml | 안 함 | 계정 id 가 원본 힙 주소(예 000055555561a100)라 글자 단위로 재현할 수 없음 |
| select | 안 함 | w/query-select 에 큰 작업이 있음 |
| draft / entry / xact | 안 함 | |
| convert | 안 함 | |
| emacs / lisp | 안 함 | |
| format / period / query / template | 안 함 | 사전 명령 |
| accounts, commodities, payees | 있음 | |
| args, echo, eval, generate, parse, script, source, reload | 있음 | |

## 질의어
- `expr 'amount>5'` 같은 질의 단어가 안 됨 (query.rs 가 단순함). w/query-select 의 query.rs 에 파서가 있음.
