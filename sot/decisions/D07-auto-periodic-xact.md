---
id: "D07"
종류: "결정"
상태: "확인 전"
title: "자동 거래 `=` 의 조건은 일부만 검사하고, 주기 거래 `~` 의 날짜는 쓰지 않는다"
applies_to: ["parser"]
checks: []
근거:
  - "src/textual_xacts.cc:59 automated_xact_directive, :180 `Expected predicate after '='`, :264-286 period_xact_directive — 원본 쪽 처리"
기댄 것: []
주인: "늘한"
확정한 사람: ""
---

# 결정
- 자동 거래 `=` 조건은 따옴표·`/…/` 패턴 오류, `X operator not followed by argument`, 앞에 `and`/`or` 만 있는 경우(`Expected predicate after '='`), `Missing ')'`, 정규식 컴파일 오류만 원본과 같게 낸다. 그 밖의 질의 문법 오류는 못 잡는다.
- 자동 거래의 서식 계정은 임시로 모두 `declared` 로 표시한다. 원본에서 `accounts` 에 보이는 것은 자동 거래가 실제로 게시물을 만든 계정뿐이다. 적용이 들어오면 이 표시는 지운다.
- 주기 거래 `~` 는 임시 거래로 균형을 맞춘 뒤 게시물만 가져오고 날짜는 쓰지 않는다.

# 이유와 적용되는 곳
- 이유: 기록 없음 (적용 기능이 아직 없어서로 보임). 늘한님이 확인.
- 적용: 자동·주기 거래를 담은 장부. 위 `accounts` 표시는 자동 거래를 쓰는 장부에서 원본과 어긋날 수 있다.
