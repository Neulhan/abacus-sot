# 옮기는 규칙 (한 화면)

근거는 `src/`·`doc/`·`./dev build/abacus` 실행 결과뿐이다. 인터넷·기억 속 테스트·기존 이식 코드 금지. 원본 C++ 는 고치지 않는다.

## 파일과 소유
- 내 작업의 `rust` 목록에 있는 파일만 고친다. 다른 파일에서 필요한 게 있으면 **이미 정해 둔 함수 서명**을 부르거나, 내 파일에 새 함수를 더한다.
- 고정 파일(아무도 안 고침): `cmd/mod.rs`(명령 표), `filters/mod.rs`(핸들러 트레이트), `err.rs`, `Cargo.toml`, `Cargo.lock`. 크레이트는 쓰지 않는다(표준 라이브러리만).
- 이미 있는 `pub` 함수·타입·필드의 이름·인자·반환 타입은 바꾸지 않는다. **더하기만** 한다. 구조체 필드를 더할 때는 `Default` 로 채울 수 있게 한다(`journal.rs` 의 `PostExt`/`XactExt` 와 `Journal` 도 같다).
- 본문이 없는 자리는 `not_yet("모듈::함수")` 가 돌려주는 오류로 끝난다. 이것을 내 작업에서 지워 나간다. 다른 사람 함수가 `아직 안 됨` 을 내면 그냥 전파한다.

## 오류
- 반환은 `Out<T>`(`err.rs`). 실패는 `fail_msg("...")`(→ `Error: ...\n`), 문맥 줄이 붙는 것은 `fail_raw(전체 글자)`, 식 오류는 `fail_expr(e)`.
- 오류 글자는 stderr 에 **그대로** 나가므로 원본 문구를 `\n` 까지 글자 단위로 같게 쓴다. 종료 코드 1(파서 오류 수 규칙 D03 은 `main.rs`).
- `panic!`, `unwrap()`/`expect()`(입력에서 올 수 있는 값), `todo!`, `unimplemented!`, 배열 범위 밖 접근 금지. 실패할 수 있으면 `Result`/`Option`.
- 명령은 오류가 나도 그때까지 `out` 에 쓴 글자는 남긴다(원본이 그렇다).

## 수·날짜
- 금액은 `amount::Amount`(분수 `BigInt`/정밀도). `f64` 로 돈을 계산하지 않는다. 여러 상품은 `value::Balance`, 동적 값은 `value::Value`.
- 날짜 `times::Date`(1970-01-01 기준 일수), 시각 `times::DateTime`. 현재 시각은 `times::current_time()`/`today()` 만 쓴다(`--now`, `TZ` 가 거기서 처리된다). `std::time` 을 직접 부르지 않는다.
- 계정·거래·게시물은 `journal.rs` 의 `Vec` 인덱스(`usize`)로 가리킨다. 참조를 저장하지 않는다.

## 이름
- Rust 관례(함수·변수 snake_case, 타입 CamelCase). 원본 이름이 있으면 그대로 snake_case(`sort_posts`, `format_posts`).
- 옵션 이름은 `opts.rs` 표의 정규형(`-` 를 `_` 로, 예 `--no-total` → `no_total`)으로 `o.has("no_total")` / `o.get("...")`.
- 명령 진입은 `pub fn run(ctx: &Ctx, args: &[String], out: &mut String) -> Out<()>` (전위 명령은 `&Opts`), 걸이는 `cmd/mod.rs` 에 이미 있다.

## 출력
- stdout 에 직접 쓰지 않는다. `out: &mut String` 이나 `filters::OutBuf` 에 쌓고 `main.rs` 가 한 번에 쓴다. `println!`/`eprintln!` 금지(디버그도).
- 글자 폭은 `width::display_width`, 열 맞춤은 `width::justify_into`. 서식 문자열은 `format::Format`.
- 후처리 체인은 `filters::PostHandler`(post/flush/clear), 끝은 `output.rs` 의 싱크.

## 확인
- 평소 `./dev cargo check --manifest-path rust/Cargo.toml`. 비교할 때만 release 빌드 후 `compare/run.sh`.
- 이미 통과하던 `compare/cases/` 는 계속 통과해야 한다(예외: `found-noargs`, D04. `register-multi_28`(`reg -X EUR`)은 이 뼈대를 세우는 시점에 이미 실패 중이었고, `register-cmd` 작업이 고친다).
- 새 비교 항목은 `compare/full/<작업 id>/<항목>/` 에, 기대 결과는 `build/abacus` 로 얻는다.
