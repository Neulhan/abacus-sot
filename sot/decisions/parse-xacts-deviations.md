---
id: parse-xacts-deviations
type: decision
status: confirmed
title: 장부 파서에서 원본과 일부러 다르게 두거나 아직 못 옮긴 것
applies_to: [parser, journal]
evidence:
  - "src/item.cc:78-86 `append_note` — 메모는 `;` 바로 뒤 글자(맨 앞 공백 포함)를 그대로 저장하고 `print_note`(src/print.cc:154-177)는 `;` 뒤에 그 글자를 그대로 낸다"
  - "./dev abacus -f a.dat reg --format '%(note)\\n' (`; note` 한 줄) → ` note` (맨 앞 공백이 있다)"
  - "src/textual_xacts.cc:1075-1093 — `assert`/`check` 줄은 항목 범위에서 식을 계산한다; rust/src/scope.rs 의 `lookup` 이 아직 비어 있어 이름이 든 식은 계산하지 못한다"
  - "src/textual_xacts.cc:1098-1105, 761-766 — UUID 태그·`Hash` 태그 처리"
checks: [ok-notes-multi, ok-tags-dates, err-check-assert, ok-auto-period]
---

# 결정
- **메모(`Post::note`, `Xact::note`)는 `;` 뒤 글자를 그대로 둔다.** 맨 앞 공백도 남고, 여러 줄이면 `\n` 으로 잇는다 (원본의 `note`). 예전 파서는 앞 공백을 잘랐고 `generate.rs` 의 `print_note` 가 공백 하나를 다시 붙였다. 지금은 `print_note` 가 `;` 뒤에 글자를 그대로 낸다. 다른 곳에서 메모를 문자열로 만들어 넣을 때도 `; ` 뒤 공백까지 넣어야 한다.
- **경고는 읽기가 끝난 뒤에 한꺼번에 stderr 로 나간다.** 파싱 중에 바로 쓰지 않고 `Journal::warnings`(오류 수와 함께)에 쌓았다가 `diag_text()` 가 오류와 순서를 맞춰 낸다. 오류가 있으면 경고도 같은 stderr 글에 순서대로 들어간다. 표준 출력과는 다른 스트림이라 바이트는 같다.
- **거래 안 `assert`/`check` 줄은 이름이 없는 식만 계산한다** (`1 == 2` 같은 식). `amount`, `account` 같은 이름이 든 식은 계산하지 않고 통과시킨다. `expr`/`eval` 줄은 계산하지 않는다.
- **자동 거래 `=` 의 조건은 일부만 검사한다.** 따옴표·`/…/` 패턴 오류, `X operator not followed by argument`, 앞에 `and`/`or` 만 있는 경우(`Expected predicate after '='`), `Missing ')'`, 정규식 컴파일 오류만 원본과 같게 낸다. 그 밖의 질의 문법 오류는 못 잡는다.
- **자동 거래의 서식 계정을 `declared` 로 표시한다.** 원본에서 `accounts` 에 보이는 것은 자동 거래가 실제로 게시물을 만들어 낸 계정뿐인데, 그 적용(`xact::apply_automated`)이 아직 없어 임시로 모든 서식 계정을 올린다. 적용이 들어오면 이 표시는 지운다.
- **주기 거래 `~` 는 임시 거래로 균형을 맞춘 뒤 게시물만 가져온다.** 날짜는 쓰이지 않는다.
- **못 옮긴 것:** UUID 태그 중복 제거와 `Hash` 검사, `<계정>` 지연 게시물의 적용(기호만 벗기고 `ext.deferred` 를 표시), `apply fixed` 고정 환율, `check_payees`. `Key:: 식` 태그는 식을 이름 없이 계산해 보고, 실패하면 원문을 값으로 둔다(원본은 오류).
