# BEM 방법론

CSS 클래스명에 BEM(Block__Element--Modifier) 방법론을 적용.

## 블록 구조

| Block | 역할 |
|-------|------|
| `header` | 페이지 헤더 (타이틀, 서브타이틀) |
| `debug` | 디버그 모드 컨트롤 |
| `controls` | 파라미터 컨트롤 패널 |
| `color-mode` | 흑백/파스텔 색상 모드 선택 |
| `camera` | 웹캠 촬영 영역 |
| `workspace` | 원본/결과 이미지 비교 영역 |
| `status` | 상태 메시지 |

## 네이밍 규칙

```
.block                    블록
.block__element           블록 내 요소
.block__element--modifier 요소의 변형
```

## 예시

```css
.controls__upload              기본 업로드 버튼
.controls__upload--capture     캡처 버튼 변형
.workspace__frame              이미지 프레임
.workspace__frame--original    원본 프레임
.workspace__frame--result      결과 프레임
.color-mode__swatch--bw        흑백 스와치
.color-mode__swatch--pastel    파스텔 스와치
.status--error                 에러 상태
```
