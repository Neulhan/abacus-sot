---
id: "S-register"
종류: "스펙"
상태: "확정"
title: "register — 열 너비, 기간 묶음, 정렬"
applies_to: ["register"]
checks: ["reg-abbrev-columns", "reg-average", "reg-by-payee", "reg-dow", "reg-format-fields", "reg-format-unknownfn", "reg-gain", "reg-head", "reg-monthly", "reg-now-month", "reg-sort-amount", "reg-weekly", "reg-yearly", "reg-zero-hidden", "format-badfmt", "env-columns"]
근거:
  - "src/format.cc:542-610 — account_abbrev_length 로 `:` 구간을 줄이는 로직 (알고리즘은 560-640 을 그대로 옮긴다)"
  - "src/value.cc:1148 — compare_by_commodity"
  - "./dev (이전 세션 기록) abacus -f full.dat reg --average Food → 첫 행 계정 `Expense:Food:Groceries` (원래 `Expenses:Food:Groceries`), 둘째 행 `Expenses:Food:Dining` 은 그대로"
  - "./dev (이전 세션 기록) reg --columns 60 Food → `Ex:Fo:Groceries`, `Exp:Food:Dining`; reg -w --columns 50 Food → `..Groceries`, `..Fo:Dining`"
  - "./dev (이전 세션 기록) reg --format '%-10(account)|%20(payee)\\n' Food → 줄이지 않고 `Expenses:Food:Groceries|              Grocer`"
  - "./dev (이전 세션 기록) reg -M → `24-Jan-01 - 24-Jan-31`, `24-Feb-01 - 24-Feb-29`, 거래 없는 달은 행 없음, 누계는 구간을 넘어 이어짐"
  - "./dev (이전 세션 기록) reg -W → 첫 구간 `23-Dec-31 - 24-Jan-06` (월요일 시작)"
  - "./dev (이전 세션 기록) reg -Y → `24-Jan-01 - 24-Dec-31` 한 구간, 같은 계정은 상품별 합산 한 행"
  - "./dev (이전 세션 기록) reg -D → `24-Jan-01 - 24-Jan-01`"
  - "./dev (이전 세션 기록) reg --dow → `Mondays`(1/1·1/15 합침), `Tuesdays`, `Saturdays` 가 요일 순서, 날짜 열은 묶음의 첫 날짜"
  - "./dev (이전 세션 기록) reg --sort -amount → EUR 행이 먼저, 그 뒤 `$` 행이 큰 순"
  - "./dev (이전 세션 기록) reg -V → 행마다 누계가 환산값, 1/1 행의 EUR 500 은 `$550.000`"
  - "./dev (이전 세션 기록) reg -p 2024/02 -M → 2월 구간 하나만"
기댄 것: ["facts/precision.md", "facts/zero-hidden.md", "facts/error-context.md"]
---

# 열과 서식
- 기본 날짜 서식 `24-Jan-01`, 기본 열 너비 80 (`--columns` 또는 `COLUMNS`).
- 기본 80 에서 계정 열 너비는 22: 23 글자 `Expenses:Food:Groceries` 는 줄고 20 글자 `Expenses:Food:Dining` 은 안 준다. 넘치는 만큼 앞 구간부터 글자를 깎는다. 같은 계정이 `Expenses:…` 로도 `Expense:…` 로도 찍히지만 그대로 살린다.
- 열이 아주 좁으면 앞이 `..` 로 잘린다.
- 사용자 `--format` 은 최소 너비만 적용하고 넘치면 줄이지 않는다.

# 기간 묶음
- 거래가 어느 구간인지는 시작이 아니라 `end_of_duration` 기준이다 (`finish` 로 판단하면 합계가 틀린다).
- 거래가 없는 구간은 행이 없다. 누계는 구간을 넘어 이어진다.
- `-W` 는 월요일 시작, 첫 구간이 거래 날짜 앞으로 확장된다. `-D` 는 시작=끝도 범위로 찍는다.
- `--dow` 는 날짜가 아닌 요일로 묶고 요일 순으로 낸다.

# 정렬·환산
- `--sort amount`: 상품이 같으면 수치, 다르면 `compare_by_commodity`(상품 기호순). 오류로 처리하지 않는다.
- `-V` 는 각 행의 날짜까지의 가장 늦은 가격으로 환산한다 (balance 의 `-V` 는 전체에서 가장 늦은 가격).
- 0 금액 행 숨김은 [facts/zero-hidden.md](../facts/zero-hidden.md).

# 추가로 확인한 것 (compare/full/register)
- `--format` 글자: `%d` 는 `--date-format`(기본 `%y-%b-%d`) 형식의 날짜(보조 날짜가 있으면 `날짜=날짜`), `%D` 는 `2024/01/15` 꼴, `%S` 파일 경로, `%b`/`%e` 게시물의 시작/끝 줄 번호. 모르는 글자는 `Error: Unrecognized formatting character: n`.
- `--sort total` 은 정렬할 때 게시물의 total 이 그 게시물의 amount 와 같다 (누계는 정렬 뒤에 계산).
- `--by-payee`: 수취인(바이트 순)마다 묶음 하나. 묶음 날짜는 가장 이른 게시물 날짜, 묶음 안은 계정 이름순 소계(가상은 괄호). 누계는 이어서 계속된다. `--dow`: 일요일부터 `Sundays`…`Saturdays` 묶음, 비는 요일은 안 나온다.
- `-A/--average`(기간 묶음 없을 때): total 칸이 누계 / (게시물 순번). `--empty` 가 같이 켜진다. 같은 거래에서 균형 때문에 갈라진 두 상품 게시물이 이어지면 순번이 올라가지 않는다 (아직 못 옮김).

# 추가로 확인한 것 (compare/full/register, 이번 세션)
- `--head N`/`--tail N` 은 **합집합**이고 음수를 받는다: `--head -3` 은 처음 3개 거래를 건너뛴다. 거래는 연속한 같은 거래의 게시물 묶음이다. 누계는 자르기 **전**에 계산된다 (자른 행도 누계에 든다).
- `-d/--display EXPR`, `--only EXPR`: 누계를 다 계산한 뒤에 행만 거른다. 거르는 식에서 `amount`, `account`, `payee`, `date`, `total` 을 쓴다.
- `--sort-xacts EXPR`: 인자를 받는다. 한 거래 안의 게시물만 그 식으로 정렬한 뒤 `--sort` 를 적용한다.
- `-X 상품`: `-V` 와 똑같이 행마다 **그 날짜의** 가격으로 환산하고 `Commodities revalued` 행이 낀다. 환산 대상만 `-V` 의 기본(가격 기록의 주 상품) 대신 `상품`이다. 재평가 행(`Commodities revalued`)은 *환산된 총계에 든 상품*의 시세만 본다: 그 상품의 시세 기록과 그 상품으로 매겨진 시세(`-X EUR` 이면 EUR 의 시세일; 보유한 AAPL 의 시세일이 아니다). 총계가 0 이 되어도 상품 자리는 남는다. 마지막 게시물 뒤로 오늘(또는 `-e`)까지 한 번 더 본다. 총계를 통째로 환산한 값과 행 값의 합이 어긋나면 `<Adjustment>` 행이 그 게시물 앞에 끼고 (표시 자리 반올림 뒤의 총계 − 게시물 금액 − 앞 총계가 0 이 아닐 때), 그 행의 수취인은 게시물의 수취인이다. `-M` 은 소계를 기간 마지막 날로 환산하고 소계 사이에 재평가 행이 낀다. `--empty` 이면 반올림하면 0 인 총계도 `$-0.00` 처럼 찍는다.
- 날짜 열 너비는 **오늘 날짜**를 `--date-format` 으로 찍은 글자 수다 (`%A` 같은 서식이면 요일 이름 길이). 고정한 날짜가 아니다.
- `Payee:` 태그(게시물 또는 거래에 적은 것)는 게시물의 수취인이 된다. 날짜·수취인 열, `--sort payee`, `--by-payee`, `payees`, `csv` 가 이 값을 쓴다. `--depth` 로 접힌 행은 거래의 수취인을 쓴다. `print` 는 거래 수취인 그대로다.
- `--group-by 식` 은 값 순서로 묶어 묶음마다 제목(`--group-title-format`, 기본 `%(value)\n`)과 따로 센 누계를 찍는다. `-T/--total 식` 은 누계 열을 식으로 바꾼다(`total` 은 누계).
- `-A`(`--average`)와 두 상품 자동 균형 게시물: 둘째 게시물의 순번과 누계가 원본과 다르다 (아직 못 옮김).
