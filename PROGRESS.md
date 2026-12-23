# PROGRESS

기준: 시작 때 compare/cases 158/160 (found-noargs 는 D01 로 제외, register-multi_28 실패), sot/cases 53/78.
지금: compare/cases 158/160, sot/cases 74/78 (남은 것: format-precmd, generate-seed, reg-gain, reg-sort-amount).
비교 항목은 compare/full/<명령>/<항목>/ 에 둔다. 작업용 스크립트는 `.scratch/` (커밋 안 함).
`./dev bash /work/.scratch/xxx_cases.sh` 꼴로 원본을 돌려 expected 를 만든다 (mk.sh, gen.sh).

## 명령 목록 (상태)
| 명령 | 상태 | 메모 |
|---|---|---|
| print (p) | 옮김 (compare/full/print 20/20) | `--generated`, `-V`, `-M/-D/--subtotal/--collapse/--depth`, `--anon`, `--pivot`, `--date/--account/--payee`, `--sort-xacts`. `apply tag` 로 붙은 태그 줄(`; :tag:`)도 찍음 |
| balance | 일부 | `-%/--percent`, `--pivot TAG` 옮김 (compare/full/balance 14개). 안 한 것: `--pivot` 금액 속성(주석 붙은 금액), `-% -E`, `--pivot-only`, `--account` |
| cleared | 옮김 (compare/full/cleared 12개) | `-E` 의 0 금액 칸은 원본과 다름 |
| register | 일부 | `--average`(기간 묶음 없을 때), `--by-payee`, `--dow`, `--format` 글자, `--sort total` 옮김 (compare/full/register 19개). 안 한 것: `--gain`, `-A` 와 두 상품 자동 균형 게시물 / `-M`, `--sort -amount` (주석 붙은 상품 비교), `register-multi_28`(-X 환산) |
| equity | 옮김 (compare/full/equity 17개) | 안 한 것: `--depth`, `-M` 같은 묶음 옵션 |
| csv | 옮김 (compare/full/csv 18개) | 사용자 지정 `--format` 은 쓰는 함수가 functions.rs 에 있는 것만 됨 |
| stats | 옮김 (compare/full/stats 18개) | `--verbose` 로그는 시간이 찍혀 재현 불가 (D04) |
| budget | 옮김 (compare/full/budget 20개) | 안 한 것: `--forecast`, `-E` 와 두 상품 0 칸, `budget --add-budget` 의 빈 예산 칸, 합성 거래에 질의가 계정 말고 걸릴 때 |
| tags | 옮김 (compare/full/tags 16개) | |
| xact / draft / entry | 옮김 (compare/full/xact 20개) | 자동 거래(`=`)는 적용 안 함. 금액 뒤 `@` 는 원본이 비정상 종료해서 항목 없음 |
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

## 최근 갱신
- period, emacs/lisp, bal --related, 옵션 이름 식별자(`date` 포함), 계정 범위 `date`(가족 최신 거래일) 정렬 지원.
- 남은 차이(퍼즈): `bal -n/--collapse`, `--average`, `-G/--gain`, `--display amount>5`, `--anon`, `--by-payee`, `--total-data`, `--percent`.
- 미이식: `format`/`template`/`parse`(힙 주소 출력, 재현 불가), `xml`(동일), `generate --seed`.
- 알려진 실패: sot/cases reg-sort-amount, reg-gain, cmd-generate-seed, cmd-format-precmd; compare/cases register-multi_28.
