---
title: "장부 파서 명세"
kind: "spec"
slice: "공통 기반"
module: "journal-parser"
rust_file: "journal.rs, parser.rs"
---

# 장부 파서

표기: 확인 칸의 명령은 원본(`abacus`)에 `-f 파일` 로 장부를 주고 돌린 것. `T(…)` 는 줄바꿈 `\n` 으로 이어 파일에 쓴 장부 내용. 출력 줄 앞 `O|`, 오류 줄 앞 `E|`. 종료 코드는 `rc=`. 줄 번호는 1부터. 근거가 `src` 인 것은 파일:줄을 적었다.

## 하는 일
텍스트 장부를 앞에서부터 읽어 거래·지시어·가격을 모은다. 명령은 읽기가 모두 끝난 뒤 실행된다. 읽는 도중 오류가 나면 그 오류를 모아 두고 다음 최상위 줄부터 계속 읽는다.

## 입력
- 장부 파일 하나 이상(`-f`). 문자 부호화는 UTF-8. 줄 끝 `\r\n` 허용. 앞머리의 BOM(`EF BB BF`)은 무시된다.
- 확인: `T(2024/01/01 x\r\n  A  $1\r\n  B\r\n)` 에 `accounts` → `A`,`B`. BOM 이 붙은 같은 내용 → 같은 결과.

## 줄 구분 규칙 (첫 글자로 정해짐; src/textual.cc:248-340)

- **JNL-1** 빈 줄은 건너뛰며, 진행 중인 거래를 끝낸다. 확인: `T(2024/01/01 x\n  A  $1\n  ; mid\n  B\n\n  C\n)` → `E| While parsing file "u6.j", line 6:` `E| Error: Unexpected whitespace at beginning of line`, rc=1(빈 줄 뒤 들여쓴 줄은 소속 거래가 없음).
- **JNL-2** 줄 첫 글자가 `;` `#` `%` `*` `|` 이면 주석 줄(무시). 첫 글자 공백·탭이면 직전 거래(또는 지시어)의 부속 줄이며, 소속이 없으면 `Error: Unexpected whitespace at beginning of line`. 최상위 주석 줄도 거래를 끝낸다: `T(2024/01/01 x\n  A  $1\n  B\n; top\n  C  $1\n  D\n)` → `line 5` 같은 오류, rc=1. 거래 안의 들여쓴 주석 줄(`  ; mid`)은 허용된다.
- **JNL-3** 첫 글자가 숫자면 거래, `=` 는 자동 거래, `~` 는 정기 거래(이 명세 범위 밖), `-` 는 옵션 줄(`--file p.j`, JNL-31), 그 밖은 지시어. `@` 나 `!` 로 시작하면 그 글자를 떼고 지시어로 본다.
- **JNL-4** 지시어는 첫 단어를 정확히 비교한다. 인자가 없으면 `E| Error: Directive 'WORD' requires an argument` (WORD 는 첫 단어, 예 `X`, `bar`, `commodity`). 단 `comment`·`end`·`test`·`python`·`Y...` 는 인자 없이도 통과(`Y` 는 JNL-24). 확인: `T(commodity)` → `While parsing file …, line 1:` + `Directive 'commodity' requires an argument`, rc=1; `T(X)` → `Directive 'X' requires an argument`; `T(@@@)` → `Directive '@' requires an argument`.
- **JNL-5** 지시어 단어표: `account`, `account-rewrite`, `alias`, `apply`, `assert`, `bucket`, `check`, `comment`, `commodity`, `def`/`define`, `end`, `expr`/`eval`, `include`, `import`, `payee`, `payee-rewrite`, `python`, `tag`, `test`, `value`, `year`. 이 표에 없고 인자가 있으면 첫 글자로 다시 갈린다: `A`(기본 계정), `C`, `D`, `N`, `P`, `Y` 는 해당 지시어, `i` `I` `o` `O` 는 시간 기록, `b` `h` 로 시작하는 줄은 통째로 무시. 그 밖은 `E| Error: Unrecognized source line '줄 전체'`. 확인: `T(foo bar)` → `Unrecognized source line 'foo bar'` rc=1; `T(zzz arg)` 같음; `T(bogusdirective arg)` → 출력 없음, rc=0(첫 글자 `b`); `T(b arg)` → 출력 없음 rc=0.
- **JNL-6** `alias 이름` 처럼 `=` 가 없는 alias 는 오류 없이 무시된다. 확인: `T(alias foo)` + `accounts` → 출력 없음, rc=0.
- **JNL-7** `comment` 줄부터 `end comment` 줄까지는 통째 무시. 확인: 에서 `comment` 블록 안에 들여쓴 줄이 있어도 무시되고 이어서 거래가 읽힘(`reg` 에 반영 안 됨).

## 거래 머리줄

형식: `날짜[=보조날짜] [상태] [(코드)] [내용]`

- **JNL-8** 날짜 구분자는 `/` `-` `.`. 월·일은 한 자리 가능. 확인: `2024/1/5`, `2024-02-07`, `2024.03.09` 모두 읽혀 `reg` 에 `24-Jan-05`, `24-Feb-07`, `24-Mar-09`.
- **JNL-9** 연도 없는 날짜(`05/06`)는 `Y`/`year` 지시어가 있으면 그 연도. 없으면 현재(`--now`)를 기준으로: **월이 현재 월보다 크면 작년, 같거나 작으면 올해**(같은 달이면 일이 더 나중이어도 올해). 확인(장부에 `12/31`, `06/01`, `05/08`, `01/01` 거래): `--now=2024/05/06` → `23-Dec-31`, `23-Jun-01`, `24-May-08`, `24-Jan-01`; `--now=2024/03/01` → `23-Dec-31`, `23-Jun-01`, `23-May-08`, `24-Jan-01`; `--now=2024/12/31` → 모두 `24-…`. 식 리터럴 `[05/06]` 은 이 규칙이 아니라 현재 연도(TIM-5).
- **JNL-10** 잘못된 날짜: 한 거래 오류로 취급. `2024/13/01` → `While parsing transaction:` / `> 2024/13/01 y` / `Error: Invalid date: 2024/13/01`. `2024/02/30` → `Error: Day of month is not valid for year`. 모두 앞에 `While parsing file "…", line N:`(N 은 머리줄 번호). `2024/ 1/1` → `Invalid date: 2024/`.
- **JNL-11** `=` 뒤 보조 날짜: `2024/03/04=2024/03/06`. 기본 보고는 첫 날짜, `--effective` 는 보조 날짜를 쓴다. 보조 날짜가 둘 이상(`a=b=c`)이면 오류 `Invalid date: 2024/01/02=2024/01/03`. 확인: `reg` → `24-Mar-04`, `reg --effective` → `24-Mar-06`.
- **JNL-12** 날짜 뒤 상태 표시: `*` 확정, `!` 보류, 없음 미확정. 그 바로 뒤 `(코드)` 가 코드(공백 없어도 됨: `!(C2)Pay2`). 상태·코드 뒤 나머지가 내용(payee). 내용이 없으면 `<Unspecified payee>`. 확인: `reg` 에서 `2024/01/02` 만 쓴 머리줄 → `24-Jan-02 <Unspecified payee>`. `--format '%(code)|%(payee)\n'` → `C1|Payee`, ` |NoState`(코드 없으면 빈 칸).
- **JNL-13** 코드는 상태 표시 직후에만 인식. 내용 중간의 `(…)`, `[…]` 는 내용의 일부. 확인: `2024/01/04 * [Bracket] (not code)` → payee `[Bracket] (not code)`.
- **JNL-14** 내용 뒤 메모: 내용과 `;` 사이에 **공백 둘 이상 또는 탭**이 있어야 메모로 갈린다. 한 칸 공백이거나 붙어 있으면 `;` 이하가 내용에 포함된다. 확인: `T(2024/01/01 Payee  ; n)` → payee `Payee`; `Payee ; n` → payee `Payee ; n`; `NoSpace; attached` → payee `NoSpace; attached`; 탭 구분 → payee 만. 메모는 `register` 기본 서식에 나오지 않는다.
- **JNL-15** 시각을 날짜 뒤에 쓰면(`2024/01/01 10:00:00 x`) 시각은 내용의 일부가 된다. 확인: `reg` → `24-Jan-01 10:00:00 x`.
- **JNL-16** 날짜만 있고 부속 줄이 없는 거래 머리줄은 오류 없이 읽혀 아무것도 만들지 않는다. 확인: `T(2024/01/01)` → 출력 없음 rc=0. 거래 하나에 계정 없이 포스팅만 없는 경우도 같다.

## 포스팅

형식: `<들여쓰기>[상태] 계정  [금액] [@/@@ 가격] [= 단언] [; 메모]`

- **JNL-17** 계정 이름과 금액 사이는 **공백 둘 이상 또는 탭** 이어야 한다. 한 칸이면 전체가 계정 이름: `T(2024/01/01 x\n  A $1\n  B)` → `E| While parsing file "q1.j", line 3:` `E| Error: Posting with null amount's account may be misspelled:` `E|   "A $1"`, rc=1. 탭은 구분자: `\tA\t$1` 정상. 한 칸 뒤 `;` 도 계정 이름에 붙는다: `  B ; c2` → 계정 `B ; c2`.
- **JNL-18** 금액이 없는 포스팅은 거래마다 하나만 허용; 거래 합계를 맞추도록 값이 채워진다(단일 상품이면 부호 반대, 상품이 여럿이면 상품마다 한 줄씩 나뉨). 둘 이상이면 `E| While parsing file "q5.j", line 5:` `E| Error: Only one posting with null amount allowed per transaction`, rc=1. 확인: `A $1 / B $1 / C / D`. 두 상품: `A $1 / B 1 EUR / C` → C 가 `$-1` 과 `-1 EUR` 두 줄(`bal` 에 `$-1` , `-1 EUR  C`).
- **JNL-19** 거래 합계는 모든 포스팅(가상 `(…)` 제외)의 금액 합이 0이어야 한다. 아니면 파서가 모은 오류 하나(JNL-35): 문맥 줄 `While parsing file "F", line L:`(L 은 거래의 마지막 줄) → `While balancing transaction from "F", lines A-B:` → 거래 원문(각 줄 앞 `> `) → `Unbalanced remainder is:` → 금액(20칸 오른쪽 정렬) → `Amount to balance against:` → 금액 → `Error: Transaction does not balance`. 확인: `A $1 / B $2` → remainder `$3`, against `$3`; 포스팅 하나만 있는 `A $1` → remainder `$1`, against `$1`. against 는 관찰된 모든 사례에서 양수 포스팅 금액의 합과 같았다(사례 3개, 규칙 일반화는 미확인).
- **JNL-20** 거래 합계 검사에서 금액이 서로 다른 상품이면 가격이 있는 포스팅의 비용으로 환산한다: `A $110 / B -100 EUR @ $1.10` 정상. `@ 단가`는 수량×단가, `@@ 총액`은 총액을 그대로 비용으로. 확인: `T(…A $110 …B -100 EUR @ $1.10)` 정상 `bal`. `A  $1 @@ ` (비용 없음) → `While parsing posting:` / `  A  $1 @@` / 캐럿 / `Error: Expected a cost amount`.
- **JNL-21** 가격 표기 없이 서로 다른 두 상품이 **부호가 반대**인 포스팅 한 쌍으로만 나타나면 거래는 균형으로 인정되고(암묵 환율이 생김, 이후 `-B` 에서 비용으로 쓰임: AMT-15), 확인: `A $110 / B -100 EUR @ $1.10` 과 `Assets:Cash 100 EUR / Assets:Bank $-110` 모두 정상. **부호가 같으면** 불균형: `A $1 / B 1 EUR` → `While balancing transaction from "j3.j", lines 1-3:` + 원문 + `Unbalanced remainder is:` / `               2 EUR` / `Amount to balance against:` / `               2 EUR` / `Error: Transaction does not balance`, rc=1(금액이 하나의 상품 `2 EUR` 로 합쳐져 나옴). 비용이 거의 맞지만 반올림 차이가 남으면(`A 100 EUR / B -$110 @ 0.9091 EUR`) 역시 불균형 오류(remainder `0` 으로 표시되나 실제는 0.001 EUR).
- **JNL-22** 괄호 식 금액: `A  ($1 + $2 * 2)` 처럼 금액 자리에 `( … )` 가 오면 식(EXP 명세)으로 계산. 괄호 없는 `$1 +` 는 `While parsing posting:` + 줄 + 캐럿 `^^^^` + `Error: Unexpected char '+' (Note: inline math requires parentheses)`. 확인: `A  ($1 + $2)` → `$3`.
- **JNL-23** 가상 포스팅: 계정을 `(…)` 로 감싸면 합계 검사에서 제외되는 가상, `[…]` 로 감싸면 가상이면서 균형을 요구한다(`[…]` 들 끼리 합이 0). 계정 이름에는 괄호가 빠진다(`accounts` 는 `V`, 그러나 `reg` 는 `(V)`/`[W]` 로 표시). `--real`(`-R`)은 가상 포스팅을 모두 제외. 확인: `T(2024/01/01 x\n A $1\n B $-1\n (V) $100\n [W] $5\n [X] $-5)` → `reg` 에 `(V)  $100`, `[W]`, `[X]` 표시; `bal` 총계 `$100`; `bal --real` → `A`,`B` 만 총계 `0`. 균형 가상이 안 맞으면 `Unbalanced remainder` 오류(JNL-19).
- **JNL-24** 포스팅 앞 상태 `*` `!` 는 그 포스팅의 상태를 정한다. 없으면 거래 머리줄의 상태를 이어받는다. 확인: `* Assets:A $10 / ! Assets:B / Assets:C` (머리줄 `*`) 에 `reg -C` → A, C 만; `reg -U` → B 만(+ 미확정 거래 포스팅); `reg --pending` → `!` 인 B 및 머리줄이 `!` 인 거래의 모든 포스팅.
- **JNL-25** 균형 단언 `= 금액`: 그 포스팅 직후 그 계정의 누적 잔액이 금액과 같아야 한다. 아니면 `While parsing file "F", line N:` / `While parsing posting:` / 줄 / 캐럿 / `Error: Balance assertion off by $10 (expected to see $1)` 형식(금액은 실제 값). 확인: `B  $-10 = $-9`(실제 잔액 −10) → `Balance assertion off by $1 (expected to see $-10)`, rc=1. 계정 이름은 별칭·적용 접두어까지 반영된 이름 기준.
- **JNL-26** 포스팅 날짜·보조 날짜: 포스팅의 메모 안 `[2024/03/03]` 은 그 포스팅의 날짜, `[=2024/02/02]` 은 보조 날짜. 확인: `A $10 ; [=2024/02/02]` / `B ; [2024/03/03]` → `reg`: A `24-Jan-01`, B `24-Mar-03`; `reg --effective`: A `24-Feb-02`, B `24-Mar-03`.

## 지시어

- **JNL-27** `account 이름` 은 계정을 "선언"한다: 거래에 안 나와도 `accounts` 목록에 나타난다(ACC 명세). 들여쓴 부속 줄(`note`, `alias` 등)은 허용. `account` 만 쓰면 `Directive 'account' requires an argument`.
- **JNL-28** `alias 별칭=실제` 는 이후 거래의 계정에서 별칭 전체 이름(또는 `별칭:하위`의 앞부분)을 실제로 바꾼다. 양쪽 공백 허용(`alias fo = Expenses:Food`). 확인: `alias A=Assets` 후 `A:Sub`, `A` 포스팅 → `accounts`: `Assets`, `Assets:Sub`. `alias bank=Assets:Bank` 후 `bank  $1,234.5` → `Assets:Bank`. 거래 이전에 선언한 별칭만 적용(선언 순서).
- **JNL-29** `Y 연도`/`year 연도` 는 이후 연도 없는 날짜의 연도. 값이 연도가 아니면 `Error: Argument 'abc' not a valid year`; `Y` 만 있으면 `Error: Directive 'Y' requires an argument`. 확인: `Y 2023` 후 `01/02` → `23-Jan-02`; `year 2020` 후 `05/06` → `20-May-06`.
- **JNL-30** `apply account 접두어` … `end apply account`: 사이 거래의 모든 계정 앞에 `접두어:` 를 붙인다. 짝 없는 `end apply account` → `Error: 'end apply account' found, but no enclosing 'apply' directive`. 확인: `apply account Foo` + 거래(A,B) → `accounts`: `Foo:A`, `Foo:B`.
- **JNL-31** `include 경로` 는 그 파일을 그 자리에서 읽는다; 상대 경로는 **include 한 파일이 있는 디렉터리** 기준. 없으면 `E| While parsing file "m2.j", line 1:` `E| Error: File to include was not found: /tmp/nonexist.j`(해석된 절대 경로), rc=1. 확인: 하위 폴더 파일 `sub/inc.j` 를 `include sub/inc.j` → 그 거래가 반영.
- **JNL-32** `commodity 심볼` + 들여쓴 `format 서식`: 그 상품의 표시 서식·소수 자리를 정한다(AMT 명세). `payee 이름`(들여쓴 `alias`)·`define 이름=식`·`tag`·`check`·`assert`: `assert 식` 이 거짓이면 `Error: Assertion failed: 1 == 2` rc=1(읽기 중단), `check 식` 이 거짓이면 표준 오류에 `Warning: "F", line N: Check failed: 식` 만 내고 계속(rc 영향 없음 — 단 같은 장부에 다른 오류가 있으면 그 오류만 센다). 확인: `T(assert 1 == 2)` → `E| While parsing file "m3.j", line 6:` `E| Error: Assertion failed: 1 == 2`; `check 1 == 2` → `Warning: "…", line 7: Check failed: 1 == 2`.
- **JNL-33** `P 날짜 심볼 가격` 는 가격 기록(AMT-16). 가격 없이 `P 2024/01/01` 이면 `Error: Pricing entry failed to parse`; 심볼만 있고 가격 없는 `P 2024/03/01 XYZ` 는 `Error: No quantity specified for amount`. `D 금액`, `N 심볼`, `A 계정`/`bucket 계정`: 인자 필요(`Directive 'D' requires an argument`), `D`/`N` 인자 없음 → 각각 오류 하나씩 → rc=2(확인 `T(D\nN\nA x)`: `D`,`N` 두 오류만 나오고 rc=2).
- **JNL-34** 자동 거래(`=`)와 정기 거래(`~`)는 이 명세의 범위 밖이다. 단 `= expr` 처럼 식이 틀리면 `While parsing automated transaction:` 문맥 + `Error: expr operator not followed by argument` rc=1.

## 오류 수집과 종료 코드

- **JNL-35** 읽기 오류는 거래·지시어 단위로 모은다. 오류 뒤에는 다음 최상위(들여쓰지 않은) 줄에서 읽기를 이어가며 오류를 낸 거래의 부속 줄은 건너뛴다. 모든 오류 문맥을 표준 오류에 읽은 순서대로 낸 뒤, 명령은 실행하지 않고 종료 코드는 오류 개수(1건이면 1). 확인: 장부에 `foo bar`(line 5) 와 `2024/13/01`(line 6) → `E| While parsing file "b5.j", line 5:` `E| Error: Unrecognized source line 'foo bar'` `E| While parsing file "b5.j", line 6:` `E| While parsing transaction:` `E| > 2024/13/01 y` `E| Error: Invalid date: 2024/13/01`, rc=2, 표준 출력 없음. 불균형 거래 둘 → rc=2.
- **JNL-36** 빈 장부(0바이트 또는 거래 없음)는 오류가 아니다: `accounts`/`bal`/`reg` 모두 출력 없음, rc=0. 확인: 빈 파일·`T(2024/01/01 x)`.
- **JNL-37** 파일 읽기 오류는 CLI 명세(CLI-15).
- **JNL-38** `--pedantic`: `account` 로 선언하지 않은 계정을 쓴 포스팅마다 오류. 확인(`account Assets:Cash` 만 선언한 장부에서 `Expenses:Food`, `Expenses:Misc` 사용) → `E| While parsing file "g.j", line 3:` `E| While parsing posting:` `E|   Expenses:Food  $5` `E| ` (빈 줄) `E| Error: Unknown account 'Expenses:Food'`, 같은 형식 line 6, rc=2, 명령 출력 없음.
- **JNL-39** `--strict`: 같은 위반을 오류가 아닌 경고로 낸다. 명령은 정상 실행(rc=0)되고, 경고는 표준 오류에 `Warning: "g.j", line 3: Unknown account 'Expenses:Food'` 와 `Warning: "g.j", line 3: Unknown commodity '$'` 형태(포스팅 줄마다 계정, 상품 순; 상품은 `commodity` 로 선언하지 않은 것, 같은 상품도 경고는 포스팅마다 반복). 확인: `abacus -f g.j --strict accounts` → 표준 출력 3계정, 위 4개 경고, rc=0.

## 늘 지켜지는 규칙
- 포스팅 순서는 파일 안 순서가 유지된다. 거래 순서도 파일(와 include 순서) 그대로이며 날짜로 자동 정렬되지 않는다(`reg` 는 읽은 순서; `-S`/`--sort` 로만 정렬). 확인: `main.j` 에서 `include` 한 2024 거래 뒤 `Y 2023` 거래, `year 2020` 거래의 `reg` 순서가 `24-Jan-01`, `23-Mar-04`, `20-May-06`.
- 최상위 줄은 항상 왼쪽 끝에서 시작해야 한다. 앞에 공백이 있으면 부속 줄.

## 미리 갖춰져야 할 조건 / 실행 뒤 보장되는 것
- 조건: 읽을 수 있는 파일. 보장: 모든 거래가 균형이고(가상 제외) 오류가 없는 경우에만 명령이 실행된다.
