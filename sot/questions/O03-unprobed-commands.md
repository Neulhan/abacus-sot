---
id: "O03"
종류: "질문"
상태: "확인 전"
title: "깊이 안 본 명령·옵션 (convert, budget, emacs, lisp, xml, csv, draft, cleared, select, equity, xact …)"
applies_to: ["convert", "budget", "emacs", "lisp", "xml", "csv", "draft", "reload", "source", "template", "select", "equity", "xact", "cleared"]
checks: ["cmd-csv", "cmd-draft", "cmd-select", "cmd-equity", "cmd-xact", "bal-cleared", "cmd-stats-now"]
근거:
  - "./dev (이전 세션 기록) abacus -f full.dat budget → 출력 없음, 코드 0 (예산 거래가 없어서인지 확인 안 함)"
  - "./dev (이전 세션 기록) abacus -f full.dat emacs Misc → 출력 없음 (0 금액이라 숨겨졌을 가능성)"
  - "소스를 줄 단위로 읽지는 않았다"
기댄 것: ["spec/select.md", "spec/equity.md", "spec/xact.md", "spec/convert.md", "facts/journal-syntax.md"]
주인: "늘한"
확정한 사람: ""
---

# 모르는 것
위 명령의 옵션 조합과 경계 동작. 한 번 돌려 본 결과는 각 스펙에 있다. `budget`, `emacs`, `lisp`, `xml`, `csv`, `draft` 는 확인한 내용이 없어 스펙 파일이 없다.
장부 지시어(`account` 하위 줄 `note`, `alias`, `commodity` 의 `format`, `define`, 상태 `!`/`*`, 코드, 보조 날짜의 모든 형태)는 일부만 돌려 봤다.
상품 표기(접두/접미, 천 단위 구분)가 섞였을 때 어느 쪽이 이기는지는 `usd-suffix` 한 건뿐이다.

# 정해지기 전까지 해도 되는 것
- 소스(`src/textual_directives.cc`, `src/textual_xacts.cc`, 해당 명령의 `src/*.cc`)대로 구현하고, 구현 후 원본과 직접 대조해 달라진 점이 있으면 사실이나 스펙으로 쓴다.
- 원본에서 한 번씩 돌려 확인한 것만 사실로 올린다.
