# parse-xacts: 장부 파서 (거래·게시물·메모·보조 날짜·자동/주기 거래)

## 통과 수
- `compare/full/parse-xacts/` 34/34 (원본 `build/abacus` 로 기대 결과를 만들었다).
- `compare/cases/` 158/160. 실패 둘은 시작할 때부터 실패하던 `found-noargs`(D04), `register-multi_28`(register-cmd 작업)이다.
- `compare/full/{balance-type,commodity-pool,cli-core}` 40/40, 40/40, 38/38 그대로.
- 항목 밖에서 원본과 직접 비교한 것(약 15개 장부 파일, `reg`/`bal`/`bal --lots`/`--strict`/`--pedantic`/`--permissive`): 오류 문맥·줄 번호·오류 개수·오류 뒤 이어 읽기·CRLF·BOM·끝 줄바꿈 없음·유니코드 공백·`Y` 짧은 날짜·`^` 줄·잔액 단언/할당·lot 단언·괄호 식 금액·`@`/`@@`/`(@)`/`@ =`·태그·`[날짜]` 메모·한글/악센트 이름이 모두 같다.

## 한 일 (`rust/src/journal.rs`)
- 줄 읽기를 원본 순서로 다시 짰다: 줄 끝 공백(유니코드 포함)·BOM 제거, 들여쓴 줄이 오류 뒤에는 조용히 건너뛰고 오류 없이 나오면 `Unexpected whitespace at beginning of line`, `^` 줄에서 읽기 끝, 오류가 나도 다음 항목부터 계속 읽기. 오류 글은 `In file included from …` → `While parsing file "<경로>", line N:` → 문맥 → `Error:` 순서이고 `While parsing transaction/posting/automated transaction/periodic transaction` 문맥이 원본처럼 `source_context`(4096바이트 제한, `<no source context>`)나 `line_context`(`^` 줄은 `beg`부터 줄 끝까지)로 나온다.
- 거래 머리: 날짜 `=` 보조 날짜, 상태 `*`/`!`(코드 앞뒤), 코드(닫히지 않은 `(` 는 한 글자만 먹음), 두 칸/탭 뒤 `;` 메모 구분, 지불처 별칭.
- 게시물(`parse_post` 전체): 상태, `( )`/`[ ]`/`< >` 계정, 계정 뒤 두 칸/탭, 별칭·`apply account` 접두·빈 하위 계정 오류, 금액·괄호 식 금액, 상품 서식 확인(`--strict` 경고/`--pedantic` 오류), 비용 `@`/`@@`/`(@)`/`@ =`, 잔액 할당·단언(날짜순 누계, 가상/실제 구분, lot 주석 보존/제거), 메모, 남은 글자 오류. `SourcePos`/`PostExt`/`XactExt` 채움(`amount_expr`, `given_cost`, `cost_virtual`, `cost_fixated`, `amount_user_annotated`, `payee`, `deferred`, `plain_tags`, `sequence`).
- 메모·태그: `item_t::parse_tags`/`parse_metadata_tags` 그대로(`[날짜=보조]`, `:a:b:`, `Key: 값`, `Key:: 식`, 대소문자 무시 키, 거래 머리 메모는 덮어쓰지 않음), `apply tag`. 메모는 `;` 뒤 글자 그대로(sot `parse-xacts-deviations`).
- 자동 거래 `=`: 이름/패턴/`::`/`enable`/`disable`/`delete`, 구분선 오류, 조건 검사, 이어진 메모·`assert`/`check`/`expr` 줄, 서식 게시물(금액 식은 `ext.amount_expr` 로 미평가). 주기 거래 `~`: 기간 검사, 게시물(들여쓰기 포함 문맥), 균형 맞춘 게시물을 `PeriodXact::posts` 로.
- `--strict`/`--pedantic`: 알 수 없는 계정·상품·태그를 경고/오류로(`Journal::warnings`, `diag_text()`).
- 균형 맞추기는 이 파일에 이미 있던 `finalize_xact` 를 계속 쓴다 (아래 "남은 것").

## 다른 작업 파일을 건드린 곳 (가장 작게)
- `rust/src/cmd/session.rs`: 읽기 오류를 낼 때 `j.errors.concat()` 대신 `j.diag_text()` 를 쓰고, 오류가 없을 때 경고를 stderr 에 쓴다 (3줄).
- `rust/src/cmd/generate.rs`: `print_note` 가 메모를 저장된 그대로 낸다 (메모가 맨 앞 공백을 가지게 되어 `; ` 의 공백을 두 번 붙이지 않게).

## 남은 것
- `xact::finalize_xact`/`apply_automated` 는 아직 "아직 안 됨"이라 파서는 `journal.rs` 안의 `finalize_xact` 를 쓰고, 자동 거래 적용은 `xact::apply_automated` 를 부르되 "아직 안 됨"이면 건너뛴다(`add_xact`). xact 작업이 끝나면 `Journal::fin` 한 곳을 그 함수 호출로 바꾸면 된다. 그 전에는 자동 거래가 거래에 붙지 않는다.
- 원본이 `There cannot be null amounts after balancing a transaction` 을 내는 경우(균형 0 + 금액 없는 게시물 + 0 금액 게시물)를 기존 `finalize_xact` 가 오류 없이 넘긴다 (게시물이 사라진다). xact 작업 몫.
- `reg` 의 날짜 열: 게시물에 `[날짜]` 메모가 있어 날짜가 다르면 원본은 다음 게시물에서도 날짜를 다시 낸다 (register-cmd 몫). `aux_date`, `has_tag` 같은 식 함수는 functions 작업에 아직 없다.
- sot `parse-xacts-deviations` 에 적은 것: 이름이 든 `assert`/`check` 식, UUID/Hash, 지연 게시물 적용, `apply fixed`, 질의 문법 오류 일부.

## 틀렸다가 고친 판단
- 예전 파서의 잔액 단언 검사를 거래를 다 읽은 뒤에 하는 것으로 두려 했으나 원본은 게시물을 읽는 즉시 검사하고 같은 거래의 앞 게시물만 센다 (뒤의 금액 없는 게시물은 아직 없다). 즉시 검사로 바꿨다.
- `=` 뒤에 `==`/`=*`/`=~` 를 허용한 예전 코드를 그대로 뒀다가 원본은 `=` 한 글자 뒤에 바로 금액을 읽는다는 걸 보고 지웠다.
- 메모를 잘라 저장하는 예전 규칙을 따르려 했으나 `%(note)` 가 원본과 달라서(맨 앞 공백) 그대로 저장하도록 바꾸고 `generate.rs` 를 맞췄다.
- 자동 거래 패턴 오류(`= /unclosed`)에 `While parsing automated transaction` 문맥을 붙였다가, 원본은 `try` 앞에서 던져 문맥이 없다는 걸 확인하고 뺐다. 주기 거래 불균형 오류에는 `While balancing transaction` 문맥이 없고 `Unbalanced remainder` 가 먼저 나온다.
- 정규식 오류 문구: Rust `regex.rs` 가 `Missing ')'` 를 내는 자리에서 원본은 Boost 문구(`Unmatched marking parenthesis ( or \(. …`)를 낸다. 자동 거래 조건에서만 그 문구로 바꿨다 (`regex.rs` 는 건드리지 않음).
