---
id: "D08"
종류: "결정"
상태: "확인 전"
title: "파서에서 아직 옮기지 않은 것 (UUID·Hash, 지연 게시물, apply fixed, check_payees, `Key::` 태그)"
applies_to: ["parser", "journal"]
checks: []
근거:
  - "src/textual_xacts.cc:1098-1105, 761-766 — UUID 태그·Hash 태그 처리"
  - "src/textual.cc:380-381 — master->apply_deferred_posts() (지연 게시물 적용)"
기댄 것: []
주인: "늘한"
확정한 사람: ""
---

# 결정
옮기지 않는다 (지금은):
- UUID 태그 중복 제거와 `Hash` 검사.
- `<계정>` 지연 게시물의 적용 (기호만 벗기고 `ext.deferred` 를 표시).
- `apply fixed` 고정 환율, `check_payees`.
- `Key:: 식` 태그는 식을 이름 없이 계산해 보고 실패하면 원문을 값으로 둔다 (원본은 오류).

# 이유와 적용되는 곳
- 이유: 기록 없음.
- 적용: 위 기능을 쓰는 장부에서 원본과 출력이 다르다. 비교 항목이 없어 영향 범위는 모른다.
