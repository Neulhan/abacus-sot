---
id: "D12"
kind: "decision"
status: "confirmed"
title: "--format 식 오류의 문맥 순서"
paths: ["register --format", "balance --format"]
evidence: ["compare/cases/register-badfmt/expected.err"]
---

# D12 `--format` 오류

**결정** 문맥은 바깥 → 안 순서다: `While calculating format expression:` 이 먼저, 그 다음 `While evaluating value expression:`, 그 다음 `While handling posting from …`. 표준 입력이면 `from streamed input:` 이고 뒤따르는 `>` 줄이 없다. 파일이면 `from "<절대경로>", line N:` 에 `>   <포스팅 줄>` 이 붙는다. 식 문법 오류는 이와 달리 `While parsing value expression:` 한 단계뿐이다.

**확인**
```
abacus -f - reg --format "%(nosuchfn)\n" < a.dat
  While calculating format expression:
    nosuchfn
  While evaluating value expression:
    nosuchfn
    ^^^^^^^^
  While handling posting from streamed input:
  Error: Unknown identifier 'nosuchfn'                      rc=1
abacus -f a.dat reg --format "%(foo)\n"   -> 같은 구조, 끝이
  While handling posting from "/tmp/t/a.dat", line 2:
  >   a  $1
  Error: Unknown identifier 'foo'
abacus -f a.dat reg --format "%(1+)\n"
  While parsing value expression:
    (1+)\n
       ^
  Error: ) operator not followed by argument               rc=1
```
