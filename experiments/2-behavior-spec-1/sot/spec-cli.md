---
title: "명령줄 처리·환경·종료 코드 명세"
kind: "spec"
slice: "공통 기반"
module: "cli"
rust_file: "main.rs, cli.rs"
---

# 명령줄 처리·환경·종료 코드

표기: `abacus` 는 원본 실행 파일. 근거 칸의 `J-P` 는 아래 "예제 장부"를 파일로 저장한 것. 확인은 모두 원본을 `TZ` 미지정(UTC), 표준 입력이 비어 있는 상태로 돌린 결과다. `O|` 는 표준 출력, `E|` 는 표준 오류.

예제 장부 `J-P` (파일 `p.j`):
```
2024/01/01 Payee here that is long
    Assets:Bank  $5
    Equity
```

## 하는 일
옵션·명령·인자를 읽고, 환경 변수와 초기화 파일을 적용하고, 장부 파일을 읽은 뒤 명령 하나를 실행하거나(일괄 모드), 명령 없이 부르면 표준 입력에서 명령을 읽는다(대화 모드).

## 입력과 옵션

- **CLI-1** 옵션과 명령은 어느 위치에든 섞여 나올 수 있다. 옵션이 아닌 첫 인자가 명령, 나머지 옵션이 아닌 인자는 그 명령의 인자다. 확인: `abacus accounts -f p.j` → `O| Assets:Bank` `O| Equity`, 종료 0.
- **CLI-2** 긴 옵션은 `--이름 값` 또는 `--이름=값`. 짧은 옵션은 `-f 값`. 확인: `abacus --file=p.j accounts` 와 `abacus -f p.j accounts` 결과 동일. `-f/tmp/p.j` 처럼 짧은 옵션 뒤에 값을 붙여 쓰면 값이 아니라 다음 짧은 옵션 글자들로 해석된다: `abacus -f/tmp/p.j accounts` → `E| Error: Illegal option -/`, 종료 1.
- **CLI-3** `--` 는 무시된다(옵션 처리 끝 표시 구실은 하지 않고 뒤 인자는 명령 인자로 이어진다). 확인: `abacus -f p.j -- accounts` → 두 계정 출력. `abacus -f p.j accounts -- A` → 패턴 `A` 로 걸러져 `O| Assets:Bank` 만 출력(대소문자 무시, ACC-6).
- **CLI-4** 같은 옵션을 반복하면 `-f` 는 누적, 나머지는 마지막 값이 이긴다. 확인: `abacus -f p.j --now=2024/05/06 --now=2024/06/01 eval today` → `O| 2024/06/01`.
- **CLI-5** 값이 필요한 옵션에 값이 없으면 오류 두 줄. 확인: `abacus -f p.j -f` → `E| While parsing option '-f'` `E| Error: No argument provided for --file`, 종료 1. `--columns` 도 같은 형태(`...for --columns`).
- **CLI-6** `--now` 는 값을 다음 인자에서도 가져간다: `abacus -f p.j --now accounts` → `E| Error: Unexpected date period token 'accounts'`, 종료 1.
- **CLI-7** 알 수 없는 옵션: `E| Error: Illegal option --bogus`(짧은 옵션이면 `Illegal option -$` 처럼 그 글자), 종료 1, 표준 출력 없음. 확인: `abacus -f p.j accounts --bogus`, `abacus eval -$5`(`-$5` 가 옵션으로 읽힘).
- **CLI-8** 값이 없는 옵션에 `=값` 을 붙여도(`--flat=1`) 오류 없이 받아들여진다. 확인: `abacus -f p.j --flat=1 bal` 정상 출력.
- **CLI-9** `--columns N` 의 N 은 정수여야 한다. 아니면 `E| Error: bad lexical cast: source type value could not be interpreted as target`, 종료 1. 이 검사는 장부를 읽는 명령(precommand 가 아닌 명령)이 옵션을 정리할 때 일어난다. 확인: `abacus -f p.j --columns=abc reg`, `COLUMNS=abc abacus -f p.j accounts` 모두 이 오류.
- **CLI-10** 폭 결정 순서: `--columns`(환경 변수 `ABACUS_COLUMNS` 포함) → 환경 변수 `COLUMNS` → 터미널 폭 → 80. 표준 입력이 터미널이 아니면 80. 확인: `COLUMNS=50 abacus -f p.j reg` 는 50열 표, `COLUMNS=50 abacus -f p.j --columns=100 reg` 는 100열 표(REG-6 의 열 너비 계산 참고), `COLUMNS=50 ABACUS_COLUMNS=100 abacus -f p.j reg` → 100열 표.
- **CLI-11** `-w`/`--wide` 는 `--columns=132` 와 같다(REG-7). `-v`/`--verbose` 는 표준 오류에 `[INFO]` 로그를 추가로 낸다(내용은 시간값이 섞여 있어 명세하지 않음, 표준 출력은 변함없음). 확인: `abacus -f p.j -v accounts` → `O|` 는 평소와 같고 `E|` 에 `Abacus starting` 등.

## 장부 파일 지정

- **CLI-12** `-f 경로`/`--file 경로` 를 여러 번 주면 모두 읽는다(순서대로, 같은 계정이 겹쳐도 한 번만 나열). 확인: `abacus -f p1.j -f p2.j accounts`(p1 은 A,B / p2 는 C,D) → `A B C D` 네 줄.
- **CLI-13** `-f -` 는 표준 입력에서 장부를 읽는다. 확인: `cat a.j | abacus -f - accounts` 정상 출력.
- **CLI-14** 환경 변수 `ABACUS_FILE`, 구형 `ABACUS`(둘 다 있으면 `ABACUS_FILE` 만) 가 장부 파일이 된다. 명령줄에 `-f` 가 하나라도 있으면 환경에서 온 파일은 전부 버려진다. 확인: `ABACUS=p3.j abacus accounts`(p3: E,F) → `E F`; `ABACUS_FILE=p3.j abacus -f p1.j -f p2.j accounts` → `A B C D`(E,F 없음).
- **CLI-15** 읽을 수 없는 파일(없음·디렉터리): `E| Error: Cannot read journal file "절대경로"`, 종료 1. 상대 경로는 현재 폴더 기준 절대 경로로 바뀌어 출력된다. 확인: `-f /tmp/nonexist` → `"/tmp/nonexist"`, `-f /tmp/` → `"/tmp/"`; 현재 폴더 `/tmp` 에서 `--file p.j -f nonexist.j accounts` → `Cannot read journal file "/tmp/nonexist.j"`(앞의 `--file p.j` 는 있어도 오류, 하나라도 못 읽으면 실패).
- **CLI-16** 장부가 지정되지 않으면(명령이 있을 때) `E| Error: No journal file was specified (please use -f)`, 종료 1. 알 수 없는 명령이어도 이 오류가 먼저. 확인: `abacus foo`, `abacus reg`. `--args-only` 와 환경 변수 없는 조합에서도 같다.
- **CLI-17** 명령이 precommand(`eval`, `expr`, `format`, `args` 등 장부를 읽지 않는 명령)이면 장부 없이도 실행된다. 확인: `abacus eval '1+2'` → `O| 3`, 종료 0 (EXP 명세).

## 환경 변수와 초기화 파일

- **CLI-18** `ABACUS_<옵션이름>`(대문자, 밑줄) 환경 변수는 해당 옵션을 준 것과 같다(명령줄이 그 뒤에 와서 덮어씀). 확인: `ABACUS_COLUMNS=100 abacus -f p.j reg` → 100열 표.
- **CLI-19** 초기화 파일: `--init-file 경로` 를 주면 그 파일, 아니면 차례로 `$XDG_CONFIG_HOME/abacus/abacusrc`, `$HOME/.config/abacus/abacusrc`, `$HOME/.abacusrc`, `./.abacusrc` 중 처음 있는 것. 파일 내용은 장부 문법이지만 옵션 줄(`--file p.j` 형식)·지시어만 허용. 확인: `printf -- '--file /tmp/p.j\n' > rc; abacus --init-file rc accounts` → 두 계정; `HOME=/tmp` 에 `.abacusrc` 를 두고 `abacus accounts` → 같은 결과; `XDG_CONFIG_HOME=/tmp/xdg`(안에 `abacus/abacusrc`) → 같은 결과. `./.abacusrc` 는 미확인.
- **CLI-20** `--init-file` 로 준 파일이 없으면 `E| Exception during initialization: Could not find specified init file "경로"`, 종료 1. 확인: `abacus --init-file /tmp/nonex accounts`.
- **CLI-21** 초기화 파일에 거래가 있으면 `E| Exception during initialization: Transactions found in initialization file '"경로"'`, 종료 1. 확인: 거래 한 건이 든 파일을 `--init-file`.
- **CLI-22** 초기화 파일 안의 잘못된 옵션은 장부 파싱 오류 형식: `E| While parsing file "rc3", line 1:` `E| Error: Illegal option --bogus`, 종료 1. 알 수 없는 지시어(`accounts`)는 `Error: Directive 'accounts' requires an argument` 처럼 지시어 오류.
- **CLI-23** `--args-only` 는 환경 변수와 초기화 파일을 모두 무시한다. 확인: `HOME=/tmp`(`.abacusrc` 에 `--file p.j`) 에서 `abacus accounts` 는 성공, `abacus --args-only accounts` → `E| Error: No journal file was specified (please use -f)`.

## 실행 모드

- **CLI-24** `--version`: 어떤 다른 인자가 있어도 아래 4줄(세 번째는 빈 줄)을 표준 출력에 내고 종료 0. 장부는 읽지 않는다.
  ```
  Abacus 1.0.0-20260930 (Release), the command-line accounting tool
  without support for gpg encrypted journals and without Python support
  
  Internal snapshot for evaluation only.
  ```
  확인: `abacus --version`, `abacus -f p.j --version`.
- **CLI-25** 명령 인자가 없으면 대화 모드: 위 4줄 배너를 표준 출력에 먼저 내고(장부를 읽기 전), 장부를 읽고, 표준 입력을 한 줄씩 명령으로 실행한다. 빈 줄·`#` 시작 줄은 건너뛰고 `quit` 로 시작하는 줄이나 입력 끝에서 끝난다. 줄마다 오류가 나도 계속하고 종료 코드는 0. 프롬프트는 표준 입력이 터미널이 아니면 출력되지 않는다. 확인: `printf 'accounts\nfoo\nbal Bank\nquit\naccounts\n' | abacus -f a.j` → 배너, 계정 목록, `bal Bank` 결과가 표준 출력, `E| Error: Unrecognized command 'foo'`, 종료 0, `quit` 뒤 `accounts` 는 실행되지 않음.
- **CLI-26** 명령 없이 장부도 없으면: 배너(표준 출력) 뒤 `E| Error: No journal file was specified (please use -f)`, 종료 1. 확인: `abacus`.
- **CLI-27** 명령 없이 `-f` 만 있고 표준 입력이 비면: 배너만 내고 종료 0. 확인: `abacus -f p.j`.
- **CLI-28** `--help` 는 `man 1 abacus` 를 실행한다. man 이 없는 환경에서는 `E| execlp: man: No such file or directory`, 종료 0. 확인: 컨테이너에서 `abacus --help`.

## 실행 순서 (밖에서 보이는 것)

- **CLI-29** 일괄 모드 순서: 환경·초기화 파일 → 옵션 → (precommand 가 아니면) 장부 전체 읽기 → 명령 이름 확인 → 실행. 그래서 장부에 오류가 있으면 알 수 없는 명령 오류보다 장부 오류가 먼저 나오고 명령 이름 오류는 나오지 않는다. 확인: 불균형 장부에 `abacus -f bad.j foo` → 불균형 오류만, 종료 1(`Unrecognized command` 없음). 깨끗한 장부에 `abacus -f p.j foo` → `E| Error: Unrecognized command 'foo'`, 종료 1.
- **CLI-30** 명령 이름은 정확히 일치해야 한다(`acc` 불가). 별칭: `bal`/`balance`/`b`, `reg`/`register`/`r`, `accounts`. 확인: `abacus -f p.j acc` → `Unrecognized command 'acc'`.

## 오류 출력과 종료 코드

- **CLI-31** 모든 오류는 표준 오류에 낸다. 오류 앞에 문맥 줄들이 먼저 나오고 마지막이 `Error: 메시지`. 표준 출력은 오류 직전까지 쓴 것을 먼저 내보낸다. 오류가 나면 해당 명령은 아무 보고도 출력하지 않는다(장부 읽기 단계 오류).
- **CLI-32** 종료 코드: 성공 0. 명령 실행 중 오류 1. 장부 파싱 중 오류는 오류를 모아 끝까지 읽은 뒤 **모은 오류의 수**를 종료 코드로 하되, 한 건뿐이면 1(JNL-35 참고). `--version`·`--help`·대화 모드는 0.
- **CLI-33** 초기화 단계(전역 객체를 만들기 전) 오류는 `Exception during initialization: ...` 로 시작한다(CLI-20, CLI-21).

## 늘 지켜지는 규칙
- 표준 출력과 표준 오류의 글자가 다르면 안 된다: 정상 보고는 표준 출력, 오류·경고는 표준 오류.
- 같은 인자·같은 장부·같은 `--now`·같은 `TZ` 에서는 출력이 항상 같다.

## 미리 갖춰져야 할 조건
- 장부 파일이 있고 읽을 수 있다(CLI-15, CLI-16).

## 실행 뒤 보장되는 것
- 파일을 쓰지 않는다. 장부는 읽기만 한다.
