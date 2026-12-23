---
title: "balance 명령 명세"
kind: "spec"
slice: "balance"
module: "balance-command"
rust_file: "cmd_balance.rs"
---

# `balance` (`bal`, `b`) 명령

표기: 예제 장부 `J-H`(파일 `h.j`, 가격 포함)와 `J-T`(파일 `t.j`). 확인 명령은 `abacus -f 파일 bal …`. 출력 앞 `O|`. 숫자 칸 너비는 `|` 뒤 첫 열부터 센다.

`J-H`:
```
P 2024/01/01 EUR $1.10
P 2024/02/01 EUR $1.20
2024/01/01 Open
    Assets:Bank:Checking  $1000
    Assets:Bank:Savings  $500
    Equity
2024/01/10 Rent
    Expenses:Rent  $400
    Assets:Bank:Checking
2024/01/12 Euro
    Assets:Cash  100 EUR
    Assets:Bank:Checking  $-110
2024/01/15 Zero
    Expenses:Zero  $0
    Assets:Cash  $0
2024/02/01 Food
    Expenses:Food:Lunch  $20
    Expenses:Food:Dinner  $30
    Assets:Bank:Checking
```
`J-T`(`t.j`):
```
2024/01/01 a
    Assets  $10
    Assets:Sub  $5
    Income:Pay:Deep  $-15
2024/01/02 b
    Assets:Sub:Leaf  $2
    Assets:Other  $3
    Income:Pay  $-5
2024/01/03 c
    Liab:One:Two  $4
    Liab:One:Two  $-4
    (Virt:X)  $9
    [Bv:Y]  $1
    [Bv:Z]  $-1
```

## 하는 일
계정별 잔액(포스팅 합)을 계정 트리 모양으로 출력하고, 마지막에 총계를 낸다. 근거: src/output.cc:193-352(표시 규칙), src/report.h:572-586(서식).

## 입력과 옵션
- 명령: `balance`, `bal`, `b`(한 글자). 인자: 질의어(ACC-6, ACC-7 과 같은 문법). 질의어는 포스팅을 거르며 그 포스팅의 계정이 표시 대상이다.
- 옵션(확인된 것): `--flat`, `--depth N`, `-E`/`--empty`, `--no-total`, `-V`/`--market`, `-X 상품`/`--exchange`, `-B`/`--basis`, `-n`/`--collapse`, `--sort 식`, `-S 식`, `--percent`, `--invert`, `-p/--period`, `-b`, `-e`, `--current`, `-R`/`--real`, `-C`/`--cleared`, `-U`, `--pending`, `-l 식`/`--limit 식`, `-d 식`/`--display 식`, `--amount-width N`, `--decimal-places N`, `--columns`(영향 없음).

## 출력 형식

- **BAL-1** 계정 한 줄 = `금액(오른쪽 정렬, 너비 20)` + 공백 2칸 + `들여쓰기(깊이×2칸)` + `이름`. 총계 줄 = 대시 20개 줄 다음 `금액(너비 20, 오른쪽 정렬)` (뒤 공백·이름 없음). 확인: `bal Rent` → `O|                $400  Expenses:Rent`(금액은 20칸에 오른쪽 맞춤). `--amount-width=30` 이면 금액 칸 너비가 30. 근거 `src/report.cc:2224` 의 기본 20.
- **BAL-2** 금액이 둘 이상의 상품이면 상품마다 한 줄(AMT-10 순서), 이름은 **마지막 줄**에만, 앞줄은 금액만. 확인: `bal` 첫 줄 `$940.00` 다음 줄 `100 EUR  Assets`.
- **BAL-3** 총계 줄(대시줄 포함)은 **표시된 계정이 둘 이상일 때만** 나온다. 계정이 한 줄뿐이면 총계 없음. `--no-total` 이거나 `--percent` 이면 항상 없음. 총계 값은 질의에 맞은 모든 포스팅의 합(표시 여부와 무관). 확인: `bal Rent` → 한 줄뿐, 총계 없음; `bal Bank Food`(J-H) → 총계 `$990.00`; `bal --empty Zero` → 한 줄(`$0.00  Expenses:Zero`), 총계 없음. 총계가 0 이면 `0`. 총계가 다중 상품이면 줄이 여럿.
- **BAL-4** 금액 표시는 AMT 명세: 상품별 서식·자리. 합이 0 이면 상품 없는 `0`(계정이 `-E` 로 강제 표시될 때는 해당 계정이 방문한 상품으로 `$0.00` 꼴).

## 트리 표시 규칙 (non-flat)

- **BAL-5** 형제 계정은 ACC-2 순서(이름 바이트 순서, `:` 보정). 계정은 포스팅을 가졌거나 후손이 표시되면 후보. 후보 계정을 표시하는 조건: (가) 표시될 후손(자기 줄을 가지는 가장 가까운 후손)이 **둘 이상**, 또는 (나) 표시될 후손이 **정확히 하나**이고 그 계정 자신이 포스팅(필터 전 기준)을 가짐, 또는 (다) 표시될 후손이 하나가 아니거나(0·2+) 계정 자신이 포스팅을 가지면서 총계가 0 이 아님(`-E` 면 무관). (다)를 만족하지 않고 후손이 정확히 하나인 계정은 이름이 합쳐져 그 후손 줄의 이름 앞부분이 된다.
- **BAL-6** 따라서 포스팅 없는 단일 경로는 `Income:Pay`, `Virt:X`, `Liab:One:Two` 처럼 콜론 이름 한 줄로 합쳐진다. 확인(J-T `bal`): `Income:Pay` 는 자체 포스팅(−5)이 있어 `Deep`(−15) 아래 줄과 함께 두 줄: `$-20  Income:Pay` / `$-15    Deep`; `Virt:X` 한 줄.
- **BAL-7** 줄의 금액은 그 계정과 모든 후손의 합(자체 포스팅 포함)이다. 확인(J-T `bal`): `Assets` 줄은 `$20`(자체 10 + Sub 7 + Other 3), `Sub` 줄 `$7`(자체 5 + Leaf 2).
- **BAL-8** 표시되는 계정의 들여쓰기 깊이는 **표시되는 조상의 수**. 합쳐진 이름(`Income:Pay`) 안의 조상은 센 값에 들지 않는다. 확인(J-T): `Deep` 은 `Income:Pay` 아래 한 단계 들여쓰기(4칸 = `  ` + 2).
- **BAL-9** 총계가 0 인 계정은 숨긴다(후손 표시 때문에 나오는 계정은 예외). 확인(J-T `bal`): `Liab:One:Two`(합 0)는 없고, `Bv`(합 0)는 후손 `Y`, `Z` 때문에 `0  Bv` 로 나온다(금액은 상품 없는 `0`). `-E` 면 `$0  Liab:One:Two`(`$0`, 이 장부는 J-T 에서 자리 0) 처럼 모두 나온다.
- **BAL-10** `-E`(`--empty`)는 장부에 선언만 된 계정(질의에 맞는 것)도 `0  이름` 으로 표시한다. 확인: 위에 `account Unused:Declared` 가 있는 장부에서 `bal -E Unused` → `0  Unused:Declared`(총계 없음); `bal -E` 전체에도 `0  Unused:Declared` 가 맨 끝 부근에 정렬되어 나온다.
- **BAL-11** `--flat`: 들여쓰기 없이 전체 이름, **자체 포스팅(필터 후)이 있는 계정만**, 금액은 그 계정 자체의 합(후손 제외). 이름은 정렬 순서. 확인(J-T `bal --flat`): `$10  Assets`, `$3  Assets:Other`, `$5  Assets:Sub`, `$2  Assets:Sub:Leaf`, `$1  Bv:Y`, `$-1  Bv:Z`, `$-5  Income:Pay`, `$-15  Income:Pay:Deep`, `$9  Virt:X`, 총계 `$9`.
- **BAL-12** `-n`(`--collapse`): 최상위 계정만 한 줄씩(합계는 후손 포함), 총계 줄은 그대로. 확인(J-H `bal -n`): `$940.00`/`100 EUR  Assets`, `$-1500.00  Equity`, `$450.00  Expenses`, 총계.
- **BAL-13** `--depth N`: 깊이 N 보다 깊은 계정의 포스팅은 깊이 N 의 조상 계정으로 합쳐 표시한다(`N=0` 은 제한 없음). 확인: `bal --depth 1`(J-H) → `Assets`, `Equity`, `Expenses` 합계만; `bal --depth 2 Expenses` → `$450.00 Expenses`, `$50.00 Food`, `$400.00 Rent`; J-T `bal --depth 2` → `Assets` 아래 `Other`, `Sub`(Leaf 없음), `Bv` 아래 `Y`,`Z`, `Income:Pay`, `Virt:X`; `bal --depth 0` → 제한 없음과 같음.
- **BAL-14** 질의가 가리킨 계정의 조상은 트리를 이루도록 함께 표시된다: `bal Sub`(J-T) → `$7  Assets` / `$7    Sub` / `$2      Leaf`; 이때 `Assets` 줄 금액은 필터 후 합(7). `bal Leaf Other` → `Assets $5`, `Other $3`, `Sub $2`, `Leaf $2`.

## 정렬
- **BAL-15** `--sort 식`/`-S 식` 은 **같은 부모 아래 형제 계정**을 그 식 값(`amount`, `total`, `-amount` 등; 계정 줄에서는 `amount` 와 `total` 이 같은 값 = 줄에 찍히는 합계) 오름차순으로 정렬한다. 부모-자식 트리 모양은 유지된다. 값이 같으면 이름 순. 확인(J-T): `bal -S amount`(또는 `--sort total`) → 최상위 `Income:Pay`(−20), `Bv`(0), `Virt:X`(9), `Assets`(20) 순; `Income:Pay` 아래 `Deep`; `Bv` 아래 `Z`(−1), `Y`(1); `Assets` 아래 `Other`(3), `Sub`(7), 그 아래 `Leaf`. `bal -S -amount` → 정반대 순서(`Assets`, 그 아래 `Sub`(7) `Leaf`, `Other`(3), `Virt:X`, `Bv`(`Y`, `Z`), `Income:Pay`). `--flat` 에서는 모든 계정이 한 목록이라 값 순서로 정렬: `bal --flat -S -amount` → `$10 Assets`, `$9 Virt:X`, `$5 Assets:Sub`, `$3 Assets:Other`, `$2 Assets:Sub:Leaf`, `$1 Bv:Y`, `$-1 Bv:Z`, `$-5 Income:Pay`, `$-15 Income:Pay:Deep`. 다중 상품 값이 끼면 순서 규칙은 미확인이다. 관찰(J-H): `bal -S -amount` → 최상위 `Assets`(`$940.00`/`100 EUR`), `Expenses`(450), `Equity`(−1500) 순, `Assets` 아래 `Cash`(100 EUR)가 `Bank`($940) 앞; `bal --sort amount` → `Assets`, `Equity`, `Expenses` 순(두 방향 모두 다중 상품인 `Assets` 가 맨 앞); 단일 상품끼리는 `Equity`(−1500) < `Expenses`(450), `Lunch`(20) < `Dinner`(30).

## 가치 환산·변환
- **BAL-16** `-V`: 모든 금액을 보고 시점의 최신 가격으로 환산(AMT-16). 확인: J-H `bal -V` → `Assets $1060.00`, `Cash $120.00`, `Bank $940.00`, 총계 `$10.00`; 환산할 수 없는 상품은 그대로.
- **BAL-17** `-X 상품`: 지정 상품으로 환산(AMT-17). 확인: J-H `bal -X EUR` → 모든 줄이 `EUR` 로(`883 EUR Assets`, `-1250 EUR Equity`, `375 EUR Expenses`, 총계 `8 EUR`; 소수 자리 없는 상품이므로 반올림). 질의와 함께: `bal -X EUR Cash Bank:Sav` → `517 EUR Assets`, `417 EUR Bank:Savings`, `100 EUR Cash`, 총계 `517 EUR`.
- **BAL-18** `-B`: 비용 기준(AMT-15). 확인: J-H `bal -B` → `Cash $110.00`, 총계 `0`.
- **BAL-19** `--invert`: 모든 금액의 부호를 뒤집는다(총계 포함). 확인: `bal --invert Expenses` → `$-450.00  Expenses` `$-50.00    Food` `$-30.00      Dinner` `$-20.00      Lunch` `$-400.00    Rent`, 총계 `$-450.00`.
- **BAL-20** `--percent`: 각 줄을 **부모 줄 총계 대비 비율**(소수 둘 + `%`)로 표시, 최상위는 `100.00%`, 총계 줄 없음. 합이 다중 상품이면 오류. 확인: `bal --percent Expenses` → `100.00%  Expenses`, `11.11%    Food`, `60.00%      Dinner`, `40.00%      Lunch`, `88.89%    Rent`. 다중 상품 합이 있는 `bal --percent` → 표준 오류 `While converting $990` `100 EUR to an amount:` `While calling function 'percent (…)':` `Error: Cannot convert a balance with multiple commodities to an amount`, rc=1(첫 두 줄에 줄바꿈이 섞임).

## 필터
- **BAL-21** `-p/-b/-e/--current/-R/-C/-U/--pending/-l/-d` 는 포스팅을 거른다. `-d`(display)는 표시할 계정 행을 거르고 총계는 바꾸지 않는다(미확인: 세부). 확인: `bal -p 'january 2024' Expenses` → `$400.00  Expenses:Rent`; `bal -b 2024/02/01 Expenses` → `$50.00 Expenses:Food` / `$30.00 Dinner` / `$20.00 Lunch`, 총계 `$50.00`; `bal -l 'amount > 100'` → 금액이 100 초과인 포스팅만(`Assets:Bank $1500.00`, `Checking $1000.00`, `Savings $500.00`, `Expenses:Rent $400.00`, 총계 `$1900.00`); `bal --real`(J-T) → 가상 포스팅 제외, 총계 `0`.
- **BAL-22** 일치하는 포스팅이 없으면 출력 없음, rc=0. 확인: `bal Nomatch`. 잘못된 정규식 `bal '('` → `E| Error: Missing ')'`, rc=1.
- **BAL-23** 가상 포스팅 `(…)` 와 `[…]` 는 기본으로 계정으로 표시되고 총계에 들어간다. 확인(J-T): `Virt:X $9` 가 표시되고 총계가 `$9`.
- **BAL-24** `-M`, `-s`, `-H`, `--count` 는 받아들여지지만 `bal` 출력을 바꾸지 않는다(관찰).

## 오류와 종료 코드
- 옵션 오류·장부 오류는 CLI/JNL 명세. 명령 실행 중 계산 오류는 표준 오류에 문맥 줄 + `Error: …`, rc=1, 이미 쓴 표준 출력은 비워 둔다.

## 늘 지켜지는 규칙
- 총계 = 질의에 맞은 포스팅 전체의 합이며, 거래가 모두 균형이므로 `--real` 이 아닐 때 가상 포스팅이 없으면 0.
- 부모 줄 금액 = 자체 + 후손 합(`--flat` 제외).

## 미리 갖춰져야 할 조건 / 실행 뒤 보장되는 것
- 조건: 장부 읽기 성공. 보장: 장부 파일을 바꾸지 않는다.
