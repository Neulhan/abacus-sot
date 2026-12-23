# cli-core 완료 보고

## 통과 수
- `compare/full/cli-core/` 38/38 (원본 `build/abacus` 로 기대 결과 생성)
- `compare/cases/` 158/160 (`found-noargs` 는 D04 로 맞추지 않는 항목, `register-multi_28` 은 register-cmd 몫 — 시작 때와 같음)
- `sot/cases/` 44/78 — 남은 실패는 eval(식 엔진), reg 옵션, strict/pedantic, 가격 지시문 등 다른 작업의 몫

## 한 것
- `opts.rs`: 전역·세션·보고서 옵션 표, 약칭(묶음 `-MC`, 값은 다음 낱말에서만 — `-fa.dat` 는 `Illegal option -.`), `--이름=값`, 한 글자 긴 이름(`--f`), `--`, 외로운 `-`(`illegal option --`), `-g`. 옵션 시점 검사(account/payee-rewrite, begin/end/now/gain-since, lot-matching, hashes, truncate)와 `While parsing option '…'` 문맥. `--now` 는 먼저 훑어 epoch 를 정함. `-p` 를 여러 번 주면 낱말을 이어 붙임. `--version`/`--help` 는 그 자리에서 빠르게 끝냄.
- `cmd/session.rs` (`Shell`): `ABACUS_*` 환경 변수(전역 → 보고서 순서), 옛 환경 변수 `ABACUS`/`ABACUS_INIT`/`PRICE_HIST`/`PRICE_EXP`, 초기화 파일(`--init-file X`, XDG/HOME/현재 폴더 순서, 옵션 줄·거래 금지·단축 옵션 오류), 첫 `-f` 가 앞선 파일 목록을 비우는 규칙, 저널 읽기(가격 DB, `-f -`, 오류 수 = 종료 코드), REPL(배너, 줄마다 옵션 다시 해석, `quit` 접두, `#` 줄, 히스토리 `!` 오류, `push`/`pop`), `--script`, `source`, `reload`, `echo`, `script`, `--options` 목록, `--output FILE`.
- `main.rs`: 이른 훑기(`--args-only`, `--init-file`)와 모드 분기만 남김.
- `precmd.rs`: `eval`, `echo`, 사용법 오류(`Usage: parse TEXT` 등). `expr` 는 원본에서 `parse` 와 같은 명령이라 그쪽으로 보냄(명령 표는 고정이라 `Shell::dispatch` 에서 처리).

## 남은 것 (못 끝냄)
- `parse`/`expr`/`args`/`query` 의 식 트리 출력(원본은 주소가 찍혀 비교 불가, O02), `format` 의 요소 목록과 샘플 게시물 렌더, `period` 의 토큰·구간 출력, `template` 의 초안 출력은 본문이 없거나 뼈대만 있음. 각각 식 엔진·서식 엔진·times 의 렉서·draft 가 노출하는 함수가 있어야 이어 붙일 수 있음.
- `-v`/`--verbose`/`--debug`/`--trace` 로그, `--master-account`, `--no-aliases`/`--recursive-aliases`(저널 쪽 필드 없음), `--input-date-format`, `--time-colon`, 보고서 옵션이 일으키는 연쇄 옵션(`limit`/`display` 문자열)은 `--options` 목록에 안 나옴.
- 저널 파서가 옵션 줄(`--strict` 같은 지시문)·`Directive 'x' requires an argument` 를 아직 원본처럼 다루지 않아 초기화 파일 안의 일부 줄과 `source` 의 오류 문구가 다름(parse-xacts 몫).

## 틀렸다가 고친 판단
- 환경 변수를 전역 범위에도, 보고서 범위에도 같은 표로 찾아서 `ABACUS_FILE` 이 두 번 들어갔다 → 첫 번째 패스는 전역 옵션 이름만 받도록 고침.
- `--options` 를 전위 명령에서 건너뛰었다 → 원본은 전위 명령도 목록을 먼저 찍는다.
- 초기화 파일의 거래 검사를 `xacts` 로 했다 → 게시물 없는 거래는 원본이 세지 않아 `posts` 로 바꿈.
- `pop` 의 단언 문구 끝에 ` !report_stack.empty()` 가 있는 것을 `cut` 으로 잘라 놓쳤다가 항목 비교로 알게 됨.
- `--script` 없는 파일을 원본처럼 기다리게 하는 시험을 `./dev` 로 돌려 10분 넘게 걸림 → 그 동작은 따라 하지 않기로 함(sot 카드).
