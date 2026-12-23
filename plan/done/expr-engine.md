# expr-engine 결과

## 통과 수
- compare/cases: 158/160 (실패 2개 `found-noargs`, `register-multi_28` 은 이 작업 전부터 실패, 다른 작업 몫)
- compare/full/expr-engine: 40/40
- 원본과 식 수백 개를 줄 단위로 비교(scratch 도구): 엔진 몫 차이 없음. 남은 차이는 아래 다른 작업 몫.

## 남은 것
- `--verbose` 트리 덤프의 실제 주소·참조 수는 맞출 수 없음 (O06). cli-core 가 `expr::set_show_info(true)` 를 불러야 함.
- `a.b` 조회(scope 값) 미지원.
- 잘못된 람다 매개변수 오류 문구에 주소가 든 덤프가 있어 주소 의존.
- 다른 작업에 부탁:
  - expr-functions: `f`, `null`, `n` 같은 함수·옵션 이름을 `Scope::lookup/call` 로 노출.
  - value: "While adding…" 문맥 줄, bool/금액 비교 오류, 시퀀스 동등, 문자열*정수.
  - regex: boost 식 정규식 오류 문구.
  - amount: `parse_bytes` 의 `used` 에 뒤따르는 공백이 들어감 (expr.rs 에서 잘라 우회).
  - cli-core / parse 명령: `print_text`, `dump_tree`, `dump_compiled` 사용 가능.

## 다른 파일을 건드린 곳
- rust/src/cmds.rs `cmd_eval`: 결과가 null 이면 아무것도 찍지 않음 (원본 동작) 한 줄.
- `expr::Node` 의 공개 필드·`Kind`·`Eval` 제거 (다른 파일에서 쓰지 않음을 grep 으로 확인). 공개 함수 추가: `set_show_info`, `Node::is_empty/text`, `print_text`, `dump_tree`, `dump_compiled`.

## 틀렸다가 고친 판단
- 이름 조회 순서: 사용자 정의가 먼저인 줄 알았으나 외부 Scope 가 아는 이름이 먼저.
- `=` / `->` 뒤 본문이 없을 때 파싱 오류로 봤으나, 컴파일 단계의 문맥 없는 "Syntax error".
- 람다는 클로저가 아니다 (동적 범위). `mk(a)=(b)->a+b; mk(1)(2)` 는 원본도 Unknown identifier.
- 호출 깊이를 한 단계 잘못 셌음 (본문은 호출 깊이와 같은 깊이).
- 금액 토큰 뒤 공백을 토큰 길이에 넣어 `^` 위치가 어긋났음 (잘라서 해결).
- `today()` 를 값 조회로 풀어 "Cannot call a date" 가 났음 (호출 이름은 lookup 을 건너뜀).
- 파싱 오류를 한 번에 많이 내던 것을 원본처럼 지연 오류로 바꿈.
- `==~` 를 전체 일치만 돌려주던 것을 캡처 그룹까지 돌려주게 함.
