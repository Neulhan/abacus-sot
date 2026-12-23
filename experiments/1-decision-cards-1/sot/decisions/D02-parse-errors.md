---
id: "D02"
kind: "decision"
status: "confirmed"
title: "파싱 오류는 모아서 낸다. 종료 코드는 오류 수"
paths: ["모든 저널 읽는 명령", "표준 오류", "종료 코드"]
evidence: ["compare/cases/found-pedantic (기대값)", "src/textual.cc:392 (error_count 던짐)", "src/main.cc:192-196"]
---

# D02 파싱 오류와 종료 코드

**결정**
1. 첫 오류에서 멈추지 않는다. 저널 전체를 읽으며 오류마다 표준 오류에 쓴다.
2. 오류가 하나라도 있으면 (저널을 읽는 명령은) 실행되지 않고 표준 출력은 비어 있다.
3. 종료 코드 = 오류 수 (256 으로 나눈 나머지).
4. 오류 문맥의 파일 이름: `-f` 파일은 절대 경로, 표준 입력(`-f -`)은 빈 문자열 `""`.
5. 문맥 줄 뒤 캐럿 줄: 가리킬 구간이 있으면 `^^^`, 줄 끝(EOF·인자 없음)을 가리키면 캐럿 줄 자리에 **빈 줄**만 나온다.

**이유** 원본이 그렇고, 줄 끝 오류를 캐럿으로 찍으면 어긋난다.

**확인**
```
abacus -f e3.dat accounts      # 거래 3개 중 2개가 불균형 (3번째는 정상)
  -> 오류 블록 2개, 표준 출력 없음, rc=2
abacus -f e3.dat foo           -> 위와 같은 오류 블록 2개, rc=2 ("Unrecognized command" 없음)
300개 불균형 거래 파일          -> rc=44
abacus --pedantic -f - accounts < a.dat   # a.dat: 거래 하나, 계정 a b
  While parsing file "", line 2:
  While parsing posting:
    a  $1
  (빈 줄)
  Error: Unknown account 'a'          rc=1
```
`found-pedantic` 기대값은 같은 모양으로 8개 오류, 종료 코드 8.
