---
title: "accounts 명령 명세"
kind: "spec"
slice: "accounts"
module: "accounts-command"
rust_file: "cmd_accounts.rs"
---

# `accounts` 명령

표기: 예제 장부 `J-G`(파일 `g.j`). 확인 명령은 `abacus -f g.j accounts …`. 출력 앞 `O|`.
```
account Unused:Declared
account Assets:Bank:Checking
2024/01/01 Open
    Assets:Bank:Checking  $1000
    Assets:Bank:Savings  $500
    Equity
2024/01/10 * Rent
    Expenses:Rent  $400
    Assets:Bank:Checking
2024/01/12 ! Euro
    Assets:Cash  100 EUR
    Assets:Bank:Checking  $-110
    (Virt:Thing)  $5
2024/02/01 Food
    Expenses:Food:Lunch  $20
    Expenses:Food:Dinner  $30
    Assets:Bank:Checking
```

## 하는 일
장부에 나온(또는 `account` 로 선언한) 계정의 전체 이름을 한 줄에 하나씩 출력한다. 근거: src/output.cc:353-430.

## 입력과 옵션
- 명령 이름은 `accounts` 뿐이다(`acc` 는 `Unrecognized command 'acc'`).
- 인자: 0개 이상의 질의어(검색 조건). 옵션: 아래.

## 출력 형식
- **ACC-1** 계정마다 한 줄, 전체 이름(콜론으로 이은 경로), 줄 끝 `\n`. 중간 부모 계정(`Assets`, `Assets:Bank`)은 자체 포스팅이 없고 선언도 없으면 나오지 않는다. 확인: `accounts` → `Assets:Bank:Checking`, `Assets:Bank:Savings`, `Assets:Cash`, `Equity`, `Expenses:Food:Dinner`, `Expenses:Food:Lunch`, `Expenses:Rent`, `Unused:Declared`, `Virt:Thing`. 종료 0.
- **ACC-2** 정렬: 전체 이름 바이트 순서(대문자 < 소문자). 단 비교 시 각 이름 뒤에 `:` 가 붙은 것처럼 비교한다. 그래서 `a`, `a:z` 보다 `a b`(공백 0x20), `a-b`(0x2D)가 먼저 나오고 `a_b`, `aa` 는 뒤. 확인: 계정 `b B A a a:z "a b" a-b a_b 1x Zed aa c` → `1x A B Zed "a b" a-b a a:z a_b aa b c` 순(한 줄씩).
- **ACC-3** 선언만 된 계정(`account Unused:Declared`)도 나온다. 부모만 선언되어도 그 이름 자체는 나온다.
- **ACC-4** 가상 계정 `(Virt:Thing)`, `[Virt:Bal]` 은 괄호를 뗀 이름으로 나온다. 확인: `Virt:Thing`.
- **ACC-5** 거래가 없는 장부는 출력 없음, 종료 0.

## 질의어 인자
- **ACC-6** 인자는 정규식(대소문자 무시, 계정 이름 어디든 일치)이며 여럿이면 하나라도 맞으면 포함(OR). 확인: `accounts bank` → `Assets:Bank:Checking`, `Assets:Bank:Savings`; `accounts Bank Food` → 두 `Bank` 계정과 `Expenses:Food:Dinner`, `Expenses:Food:Lunch`.
- **ACC-7** `and`, `or`, `not`(전위), 괄호, 접두 키워드 `payee`, `code`, `note`, `tag`, `expr` 를 쓸 수 있다. 확인: `accounts Rent and Expenses` → `Expenses:Rent`; `accounts not Expenses` → 6개(`Assets:Bank:Checking`, `Assets:Bank:Savings`, `Assets:Cash`, `Equity`, `Unused:Declared`, `Virt:Thing`; `Expenses` 제외); `accounts '^Exp' or Equity` → `Equity`, `Expenses:Food:Dinner`, `Expenses:Food:Lunch`, `Expenses:Rent`; `accounts payee Euro` → `Assets:Bank:Checking`, `Assets:Cash`, `Virt:Thing`(payee 가 Euro 인 거래의 계정).
- **ACC-8** 선언만 된 계정은 질의어가 그 이름에 일치할 때만 나온다. 확인: `accounts bank` 에 `Unused:Declared` 없음. `payee Euro` 에 `Unused:Declared` 없음.
- **ACC-9** 잘못된 정규식: `accounts 'a('` → `E| Error: Missing ')'`, rc=1, 출력 없음.

## 옵션
- **ACC-10** `--count`: 각 줄 앞에 그 계정의 포스팅 수와 공백 하나. 선언만 된 계정은 `0`. 확인: `accounts --count` → `4 Assets:Bank:Checking`, `1 Assets:Bank:Savings`, `1 Assets:Cash`, `1 Equity`, `1 Expenses:Food:Dinner`, `1 Expenses:Food:Lunch`, `1 Expenses:Rent`, `0 Unused:Declared`, `1 Virt:Thing`. `--count --count` 도 같음.
- **ACC-11** 날짜 필터 `-b/--begin`, `-e/--end`, `-p/--period`, `--current`: 그 구간에 포스팅이 있는 계정만. 선언만 된 계정은 `-b`·`-p`(시작이 있는 기간)에서는 빠지고 `-e` 에서는 남는다. 확인: `accounts -e 2024/01/11` → `Assets:Bank:Checking`, `Assets:Bank:Savings`, `Equity`, `Expenses:Rent`, `Unused:Declared`(선언 계정 포함); `accounts --count -p 2024/02` → `1 Assets:Bank:Checking`, `1 Expenses:Food:Dinner`, `1 Expenses:Food:Lunch`(`--count` 는 필터를 통과한 포스팅만 센다); `accounts -b 2024/02/01` → `Assets:Bank:Checking`, `Expenses:Food:Dinner`, `Expenses:Food:Lunch`; `accounts -p 2024/01` → `Assets:Bank:Checking`, `Assets:Bank:Savings`, `Assets:Cash`, `Equity`, `Expenses:Rent`, `Virt:Thing`.
- **ACC-12** 상태 필터: `-C`(`--cleared`)는 확정(`*`)된 포스팅의 계정, `-U`(`--uncleared`)는 확정 아닌 포스팅(`!` 포함)의 계정, `--pending` 은 `!`. 선언만 된 계정은 `-C`, `-U` 에서는 그대로 남는다. 확인: `accounts -C` → `Assets:Bank:Checking`, `Expenses:Rent`, `Unused:Declared`; `accounts -U` → `Assets:Bank:Checking`, `Assets:Bank:Savings`, `Assets:Cash`, `Equity`, `Expenses:Food:Dinner`, `Expenses:Food:Lunch`, `Unused:Declared`, `Virt:Thing`.
- **ACC-13** `-R`/`--real`: 가상 포스팅의 계정(`Virt:Thing`)을 뺀다. 확인: `accounts --real` → `Virt:Thing` 만 빠진 8개.
- **ACC-14** 다음 옵션은 받아들여지지만 목록을 바꾸지 않는다(관찰): `--flat`, `--depth 2`, `-E`/`--empty`, `--sort -account`. 확인: 각각 `accounts` 와 같은 9줄. `--tree` 는 옵션이 아니다: `E| Error: Illegal option --tree`, rc=1.
- **ACC-15** `-l 식`/`--limit 식`: 식이 참인 포스팅만 센다(BAL-16).

## 오류와 종료 코드
- 장부 오류·옵션 오류는 CLI 명세. 일치하는 계정이 없어도 오류 아님(출력 없음, rc=0). 확인: `accounts zzz` (질의가 하나도 안 맞음) → 출력 없음 rc=0.

## 늘 지켜지는 규칙
- 같은 계정은 한 번만 나온다(여러 `-f`, 여러 거래에서도).
- 출력 줄 수 ≤ 장부의 서로 다른 계정 수.

## 미리 갖춰져야 할 조건 / 실행 뒤 보장되는 것
- 조건: 장부가 오류 없이 읽힌다. 보장: 표준 출력 외 부수 효과 없음.
