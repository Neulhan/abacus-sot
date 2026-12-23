---
title: "register 명령 명세"
kind: "spec"
slice: "register"
module: "register-command"
rust_file: "cmd_register.rs"
---

# `register` (`reg`, `r`) 명령

표기: 예제 장부 `J-R`(파일 `r.j`) 외에는 각 조항에 장부를 적었다. 확인 명령은 `abacus -f 파일 reg …`. `T(…)` 는 `\n` 으로 이은 장부. 출력 앞 `O|`.

`J-R`:
```
2024/01/01 Open
    Assets:Bank:Checking  $1000
    Assets:Bank:Savings  $500
    Equity
2024/01/10 * Rent
    Expenses:Rent  $400
    Assets:Bank:Checking
2024/01/12 Shop
    Expenses:Food  $30
    Assets:Cash  -$30
2024/02/01 Shop
    Expenses:Food  $20
    Assets:Bank:Checking
```

## 하는 일
조건에 맞는 포스팅을 거래 순서대로 한 줄씩 보이고 누적 합(running total)을 함께 낸다. 근거: src/report.h:1208-1243(기본 서식), src/report.cc:118-400(열 너비).

## 입력과 옵션
- 명령: `register`, `reg`, `r`. 인자: 질의어(ACC-6/7 문법: 정규식은 **계정 이름**에 대한 대소문자 무시 검색, `payee X`, `code X`, `note X`, `tag X`, `expr '식'`, `and`/`or`/`not`).
- 옵션(확인된 것): `-w`/`--wide`, `--columns N`, `--date-width/--payee-width/--account-width/--amount-width/--total-width N`, `--abbrev-len N`, `-y`/`--date-format`, `-M -W -D -Y`, `--monthly --weekly --daily --yearly --quarterly`, `-p/-b/-e/--current`, `-s`/`--subtotal`, `-n`/`--collapse`, `-A`/`--average`, `-r`/`--related`, `--head N`, `--tail N`, `-S 식`/`--sort 식`, `--period-sort`, `-P`/`--by-payee`, `-E`/`--empty`, `-R`/`--real`, `-C -U --pending`, `-V -X -B`, `-F 서식`/`--format 서식`, `-l`/`--limit`, `-d`/`--display`, `--depth N`, `-j`, `--dow`, `--no-total`(영향 없음), `--count`(영향 없음).

## 출력 형식

- **REG-1** 기본 줄 = `날짜` + ` ` + `payee` + ` ` + `계정` + ` ` + `금액` + ` ` + `누계` (각 열을 정해진 너비로 맞춘 뒤 공백 한 칸으로 이음). 날짜·payee·계정은 왼쪽 맞춤, 금액·누계는 오른쪽 맞춤. 80열 기준 너비는 날짜 9, payee 21, 계정 22, 금액 12, 누계 12(REG-6). 줄 끝 공백은 없다. 확인(J-R `reg Food`): `O| 24-Jan-12 Shop                  Expenses:Food                   $30          $30`.
- **REG-2** 거래의 첫 포스팅 줄에만 날짜와 payee 가 나온다. 나머지 포스팅은 날짜·payee 자리가 빈칸. 같은 payee 가 연속된 다른 거래라도 각 거래의 첫 줄에는 날짜·payee 를 쓴다. 확인: `reg`(J-R) 에서 `24-Jan-01 Open  Assets:Bank:Checking …` 다음 줄 `                                Assets:Bank:Savings …`.
- **REG-3** 날짜는 `%y-%b-%d`(TIM-7). 날짜가 열을 넘으면 자르지 않고 그대로 써 뒤 열이 밀린다.
- **REG-4** 누계: 보고에 포함된 포스팅의 금액을 출력 순서대로 더한 값. 합이 0 이면 `0`(상품 없는 0). 누계가 다중 상품이면 상품별로 한 줄씩이며, **첫 줄만 포스팅 줄**이고 나머지 줄은 날짜·payee·계정·금액 자리가 비고 누계 열만 있다(오른쪽 맞춤, 같은 열). 확인: `T(2024/03/01 x\n A $10\n B 5 EUR\n C $-10\n D -5 EUR)` `reg` →
  ```
  24-Mar-01 x                     A                               $10          $10
                                  B                             5 EUR          $10
                                                                             5 EUR
                                  C                              $-10        5 EUR
                                  D                            -5 EUR            0
  ```
  누계 줄 순서는 상품 심볼 바이트 순(AMT-10)이고 추가 줄의 누계는 같은 열(폭 12, 오른쪽 끝 80)에 정렬된다.
- **REG-5** 금액 열에 다중 상품 값이 오는 경우(`-s`/구간 합계)도 같은 방식으로 줄이 늘어난다.

## 열 너비 (`COLUMNS`, `--columns`, `-w`)

- **REG-6** 전체 폭 `W`: `--columns`(또는 환경 `ABACUS_COLUMNS`) → 환경 `COLUMNS` → 터미널 폭 → 80(CLI-10). `W` 가 0 이하면 열 너비가 설정되지 않아 `reg` 가 `bad lexical cast` 오류로 실패한다(확인: `--columns=0 reg` → `While evaluating value expression:` … `Error: bad lexical cast: source type value could not be interpreted as target`, rc=1; 오류 문맥 줄이 수 줄 나옴).
  - 날짜 너비 `dw` = (`--date-format` 으로 `--now` 날짜를 찍은 글자 수), 기본 9.
  - payee = `floor(W×0.263157)`(구간 보고 `-p`로 기간이 들어가면 `dw+3`), 계정 = `floor(W×0.302631)`, 금액 = `floor(W×0.157894)`, 누계 = 금액.
  - 합계 `T = 4 + dw + payee + account + amount + total` 이 `W` 보다 크고 `account > 5`, `payee > 5` 이면 `T ≤ W` 가 될 때까지 반복: 계정을 1 줄이고 `T` 도 1 감소; 여전히 `T > W` 면 계정을 1 더 줄이고; 여전히 `T > W` 면 payee 를 1 줄인다.
  - 개별 너비 옵션(`--date-width`, `--payee-width`, `--account-width`, `--amount-width`, `--total-width`) 중 하나라도 있으면 줄이기를 하지 않고 준 값은 그대로, 나머지는 위 공식값.
  - 확인(열 너비 = 줄 안에서 계정 이름이 시작하는 위치와 줄 전체 길이로 측정, `reg Exp`): 폭 → (payee, 계정, 금액=누계, 줄 길이): 20 → (5,6,3,30), 30 → (5,5,4,31), 40 → (8,7,6,40), 50 → (12,11,7,50), 60 → (14,15,9,60), 70 → (17,18,11,70), 80 → (21,22,12,80), 90 → (23,26,14,90), 100 → (26,30,15,99), 120 → (31,36,18,116), 132(`-w`) → (34,39,20,126), 200 → (52,60,31,187). 줄 길이 = `9+1+payee+1+계정+1+금액+1+누계`. `COLUMNS=100` 도 같은 방식(CLI-10).
- **REG-7** `-w`(`--wide`)는 `--columns=132`. 단 `-w` 는 `-f` 값처럼 뒤따르는 인자를 먹지 않는다(`-f x.j -w reg Exp` 정상).
- **REG-8** 금액·누계 칸보다 긴 값은 자르지 않고 칸을 넘겨 쓴다(앞 열이 밀리지 않고 그 값 앞 공백이 줄어듦): `T(A $1,234,567.89)` 에서 `$1,234,567.89`(14자)가 12칸 열을 넘쳐 앞 공백 한 칸으로만 구분.
- **REG-9** payee 가 칸보다 길면 `앞 (너비−2)글자 + ".."`. 칸 너비가 3 미만이면 앞 너비글자만(점 없음). 계정 이름이 길면 아래 약어 규칙. 확인: payee `A very long payee name that goes on and on` → 21칸에서 `A very long payee n..`, `--columns=40` 에서 `A very..`, `--columns=120` 에서 `A very long payee name that g..`, `-w` 에서 `A very long payee name that goes..`.
- **REG-10** 계정 이름 약어(`--abbrev-len`, 기본 2): 계정 이름의 표시 너비 `L` 이 칸 너비 `w` 이하이면 그대로. `w < 3` 이면 앞 `w` 글자. 그 밖에 `--abbrev-len` 이 0 보다 크면 아래 절차(0 이면 앞 `w-2` 글자 + `..`):
  1. 이름을 `:` 로 나눈 구간들의 길이를 `len[0..n-1]`, 넘친 양 `over = L - w`, `Lm = L - len[n-1]`, 회차 `it = 1`.
  2. `over > 0` 인 동안 한 바퀴를 돈다. 바퀴 안에서 구간 `k = 0..n-2` 를 차례로 보며(`over == 0` 이면 즉시 끝) `c = n-1-k`: 줄일 양 `a` = (`over == 1` 이면 1, 아니면 `ceil(over × ((len[k] + 3c) × it) / (Lm − c))`); `a == 0` 이면 1; `a > over` 이면 `over`; `a` 를 `len[k] − min(len[k], abbrev)` 이하로 제한; `a > 0` 이면 (구간 끝에서 `a` 글자를 뗀 자리의 마지막 글자가 공백이면 `a` 를 늘려 공백을 피한 뒤) `len[k] −= a`, `over −= a`(0 미만이면 0).
  3. 한 바퀴에서 `over` 가 변하지 않으면 중단, 아니면 `it += 1` 하고 다시.
  4. 결과 = 각 구간(마지막 제외)을 앞 `len[k]` 글자로 자른 것을 `:` 로 이은 뒤 마지막 구간 전체. 아직 `over > 0` 이면 결과의 **끝 `w-2` 글자** 앞에 `..` 를 붙인다.
  확인(80열, 계정 칸 22): `Assets:Checking:Savings:Deep:Very:Long:Account`(46자) → `..:Sa:De:Ve:Lo:Account`(약어 결과 `As:Ch:Sa:De:Ve:Lo:Account` 25자가 22 초과여서 4번 적용); `--columns=120`(칸 36) → `As:Che:Saving:Deep:Very:Long:Account`; `-w`(칸 39) → `As:Check:Savings:Deep:Very:Long:Account`; `--columns=40`(칸 7) → `..count`, `Income:Salary` → `..alary`; `Expenses:Food` → `Ex:Food`; `Assets:Cash` → `As:Cash`.
- **REG-11** 유니코드는 글자의 표시 너비(한글 등은 2칸)로 맞춘다. 확인: `식당 점심`(표시 너비 9)은 21칸에서 뒤에 12칸 공백, 금액 `₩1,000` 정상 정렬.

## 구성 규칙 (어떤 포스팅이 줄이 되나)

- **REG-12** 금액이 0 인 포스팅은 `--empty`(`-E`) 가 없으면 줄에서 빠진다(누계에는 영향 없음). 확인: `T(2024/01/02 Z\n A $0\n B $0)` → 줄 없음; `-E` → `A 0 0`. 구간 보고에서 `-E` 면 포스팅 없는 구간이 `<None>` 계정 행(`0`, 직전 누계)으로 나온다.
- **REG-13** 질의 필터(`reg Food`): 일치하는 포스팅만 줄이 되고 누계도 그 줄만 합친다. 확인: `reg Food` → 누계 `$30`, `$50`.
- **REG-14** `-r`(`--related`): 질의에 **일치한** 포스팅 대신 같은 거래의 **다른** 포스팅을 보인다. 확인: `reg Food -r` → `24-Jan-12 Shop Assets:Cash $-30 $-30`, `24-Feb-01 Shop Assets:Bank:Checking $-20 $-50`.
- **REG-15** `--head N` 은 앞의 N 줄, `--tail N` 은 뒤의 N 줄만(누계는 선택한 줄 안에서 이어짐이 아니라 전체 누계 중 해당 줄 값). 확인: `reg Food --head 1` → 첫 줄(`$30 $30`), `--tail 1` → 마지막 줄(`$20 $50`, 누계가 50 인 것으로 보아 전체 기준). `--head=abc` → `E| Error: bad lexical cast: …`, rc=1.
- **REG-16** `-S 식`/`--sort 식`: 필터 후 포스팅을 식 값 오름차순으로 정렬해 출력하고 누계는 정렬된 순서대로 다시 계산. 확인: `reg -S -amount`(J-R) → 금액 내림차순 `$1000 $500 $400 $30 $20 $-20 $-30 $-400 $-1500`, 누계 `$1000 $1500 $1900 $1930 $1950 $1930 $1900 $1500 0`; `reg --sort payee Expenses` → `Rent`(`$400 $400`), `Shop`(`$30 $430`), `Shop`(`$20 $450`). 같은 값은 입력 순서 유지(안정 정렬).
- **REG-17** `-n`(`--collapse`): 한 거래의 포스팅들을 하나로 합쳐 `<Total>` 계정 한 줄로. 확인: `T(2024/01/03 Multi\n Exp:A $1\n Exp:B $2\n Exp:C $3\n Cash)` 에 `reg Exp -n` → `24-Jan-03 Multi <Total> $6 $6`. 포스팅이 하나뿐인 거래는 그대로(`reg Food -n` 변화 없음).
- **REG-18** `-P`(`--by-payee`): payee 별로 합쳐 한 줄(날짜는 그 payee 의 첫 거래). 확인: `reg -P Food` → `24-Jan-12 Shop Expenses:Food $50 $50`.
- **REG-19** `-A`(`--average`): 누계 열이 누적 합이 아니라 그 시점까지의 **평균**(포스팅 수로 나눔). 확인: `reg Food -A` → `$30 $30`, `$20 $25`. 구간 보고에서 `-M --average` → 구간 단위로 계산(`Expenses:Food $30 $30`, `Expenses:Rent $400 $400`, 다음 구간 `Expenses:Food $20 $25`).
- **REG-20** `-l 식`/`--limit 식`: 포스팅 단위 필터. 확인: `reg -l 'amount > 25' Expenses` → `$400 $400`, `$30 $430`. `-d 식`/`--display 식`: 표시할 줄만 거름(누계는 거른 줄 포함 전체). 확인: `reg --display 'date > [2024/01/10]' Expenses` → `24-Jan-12 … $30 $430`, `24-Feb-01 … $20 $450`(누계가 400 에서 이어짐).
- **REG-21** `--depth N`: 계정 이름을 앞 N 단계로 줄이고, **같은 거래 안에서** 이름이 같아진 포스팅은 한 줄로 합친다(거래가 다르면 합치지 않음). 확인: 거래 `Exp:A $1 / Exp:B $2 / Exp:C $3 / Cash` 에 `reg --depth 1` → `Exp $6 $6`, `Cash $-6 0`; R2 장부 `reg --depth 1 Expenses` → `Expenses $4 $4`, `Expenses $5 $9`, `Expenses $20 $29`(거래별 한 줄); `--depth=1 --flat` 도 같음.
- **REG-22** `-R` 은 가상 포스팅 제외, `-C` 확정만, `-U` 미확정(`!` 포함)만, `--pending` `!` 만(JNL-24). `--effective` 는 보조 날짜로 날짜 열을 바꾼다(JNL-11). `-V`/`-X`/`-B` 는 AMT 명세. 확인: `reg -C`(J-R) → `Rent` 거래 두 줄만, 누계 `$400` `0`.
- **REG-23** `-j` 는 `날짜(YYYY-MM-DD) 숫자` 만 출력하는 플롯용 서식. 확인: `reg -j Food` → `2024-01-12 30`, `2024-02-01 20`.
- **REG-24** `--dow`: 요일별로 묶어 payee 열에 `Mondays` 같은 이름을 쓰고 요일 이름 순이 아니라 합계가 있는 요일의 거래 날짜 역순(관찰: 3개 요일에서 날짜 내림차순)으로 나열. 확인: 장부 `2024/1/5`(금), `2024-02-07`(수), `2024/04/15`(월) → `24-Apr-15 Mondays`, `24-Feb-07 Wednesdays`, `24-Jan-05 Fridays`. 규칙 일반화는 미확인.

## 구간 보고 (`-M -W -D -Y`, `--quarterly`, `-p 기간길이`)

- **REG-25** 구간 보고는 거래가 있는 구간만, 구간 안에서 **계정별로 합친** 행을 계정 이름 순으로 낸다. 행의 날짜 열에 구간 시작 날짜, payee 열에 `- 구간 마지막 날`, 이어서 계정, 금액(구간·계정 합), 누계. 같은 구간의 둘째 행부터는 날짜·payee 가 빈칸. payee 열 너비는 `dw+3`(REG-6). 확인: `reg A -M`(TIM 장부) → `24-Jan-01 - 24-Jan-31  A  $1  $1` …; 2024/03 의 두 거래는 `$7` 한 행.
- **REG-26** 두 계정 이상: `T(2024/01/05 a\n Expenses:A $1\n Assets:B\n 2024/02/07 b\n Expenses:A $2\n Assets:B)` 에 `reg -M` → `24-Jan-01 - 24-Jan-31  Assets:B $-1 $-1` / `                        Expenses:A $1 0` / `24-Feb-01 - 24-Feb-29  Assets:B $-2 $-2` / `                        Expenses:A $2 0`(행이 계정 이름 순).
- **REG-27** `-s`(`--subtotal`) 단독: 구간 없이 전체를 한 구간으로, 계정별 합 행들. 날짜 열 `첫 거래일`, payee 열 `- 마지막 거래일`(payee 너비는 기본 21). 확인: `reg Food -s`(J-R) → `24-Jan-12 - 24-Feb-01           Expenses:Food  $50  $50`; `reg Exp -s`(Multi 장부) → `24-Jan-03 - 24-Jan-03           Exp:A $1 $1` / `Exp:B $2 $3` / `Exp:C $3 $6`; `reg --subtotal -M Expenses` → 한 구간에 `Expenses:Food $50 $50`, `Expenses:Rent $400 $450`.
- **REG-28** `--daily`(`-D`): 하루 단위(거래 있는 날만) `24-Jan-05 - 24-Jan-05`.
- **REG-29** 구간 보고에서 `-E` 면 비는 구간 행: `24-Mar-01 - 24-Mar-31  <None>  0  $3`(누계는 직전 값).

## 서식 지정 (`--format`, `-F`)

- **REG-30** `--format 서식` 은 기본 서식 전체를 대체한다. 서식 문법: 일반 글자는 그대로, `\n` `\t` 이스케이프, `%(식)` 은 식 값, `%-20(식)` 왼쪽 맞춤 폭 20, `%20(식)` 오른쪽 맞춤 폭 20, `%%` 는 `%`. 확인(J-R `reg Food`): `--format '%(date) %(payee) %(amount)\n'` → `O| 2024/01/12 Shop $30`, `O| 2024/02/01 Shop $20`(`date` 의 기본 글자는 `YYYY/MM/DD`); `-F '%-10(account)|%10(total)\n'` → `O| Expenses:Food|       $30`, `O| Expenses:Food|       $50`(계정이 10칸보다 길어도 자르지 않음).
- **REG-31** 서식 `%(code)`, `%(payee)`, `%(note)`, `%(state)`, `%(cleared)`, `%(pending)` 등 변수: `code` 코드, `payee` 내용, `note` 메모(없으면 빈 글자), `cleared`/`pending` 은 `true`/`false`. 확인: JNL-12~14.
- **REG-32** 서식 안 식 오류는 `While evaluating value expression:` 문맥 뒤에 `While handling posting from "파일", line N:` 와 `> 포스팅 원문`이 붙고 `Error: …`, rc=1(여러 `While calling function` 중첩 줄이 섞임; 세부 글자는 미확인).

## 오류와 종료 코드
- 질의·옵션·장부 오류: CLI/JNL 명세. `--head=abc` 등 숫자 옵션 값 오류: `Error: bad lexical cast: source type value could not be interpreted as target`, rc=1.
- 일치하는 포스팅이 없으면 출력 없음, rc=0.

## 늘 지켜지는 규칙
- 누계는 출력 순서대로 이어지며(`--head`/`--tail`/`-d` 는 줄을 숨길 뿐 누계를 다시 시작하지 않음, 정렬은 정렬 뒤 재계산), 한 보고의 마지막 누계는 선택된 포스팅 전체의 합.
- 날짜·금액 열은 항상 같은 너비, 줄은 `\n` 으로 끝난다.

## 미리 갖춰져야 할 조건 / 실행 뒤 보장되는 것
- 조건: 장부 읽기 성공. 보장: 장부 변경 없음.
