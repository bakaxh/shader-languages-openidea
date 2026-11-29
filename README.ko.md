# OpenIDEA용 Shader Languages 지원

[English](README.md) | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | 한국어

[OpenIDEA](https://github.com/l0ng-ai/openidea)에 GLSL, HLSL, WGSL 언어 지원을 제공하는 플러그인입니다.

## 기능

- **파일 인식**: `.glsl` / `.vert` / `.frag` / `.geom` / `.comp` 등의 GLSL 확장자, `.hlsl` / `.hlsli` / `.fx` 등의 HLSL 확장자, `.wgsl` / `.wgslinc`
- **구문 강조**: 키워드, 타입, 내장 함수, 내장 변수, 숫자, 문자열, 주석, 문서 주석, 전처리기 지시문
- **구조 보기 및 접기**: 함수, 구조체, 상수, 변수; 중괄호 접기, 여러 줄 주석 접기, 지시문 줄 접기
- **코드 완성**: 언어 키워드 / 타입 / 내장 함수, 현재 파일의 로컬 심볼, 셰이더 라이브 템플릿(`vmain`, `fmain`, `vsmain`, `psmain`, `vs_main`, `fs_main`, `cbuffer` 등)
- **호버 정보**: 키워드, 타입, 내장 함수에 대한 간단한 설명
- **정의로 이동**: 현재 파일 내 심볼로 이동
- **진단**: 괄호 불일치, 닫히지 않은 괄호, 닫히지 않은 블록 주석과 문자열
- **파일 템플릿**: GLSL 정점 / 조각, HLSL 정점 / 픽셀, WGSL 셰이더 모듈
- **언어 서버**: `glsl_analyzer`(GLSL), `hlsl-lsp`(HLSL), `wgsl-analyzer`(WGSL) 선택적 연동; 해당 `process:` 권한 승인 필요

## 빌드 및 설치

Rust 도구 체인과 `wasm32-wasip2` 타깃이 필요합니다.

```bash
# 플러그인 CLI 설치 (최초 1회)
cargo install --locked --git https://github.com/l0ng-ai/openidea ide-host --bin openidea-plugin

# 네이티브 타깃에서 단위 테스트 실행
cargo test

# WASM 컴포넌트 빌드 및 플러그인 패키지 검증
openidea-plugin build

# 로컬 IDE에 연결
openidea-plugin link
```

OpenIDEA의 `Settings › Plugins`에서 플러그인을 다시 로드하세요.

전체 디렉터리를 플러그인 패키지로 배포할 수도 있습니다. `dist/plugin.wasm`은 `openidea-plugin build`가 생성합니다.

## 프로젝트 구조

```text
ShaderLanguages/
├── plugin.toml              # 플러그인 매니페스트
├── Cargo.toml               # Rust 플러그인 crate
├── languages/               # 세 언어의 definitions
├── src/
│   ├── lib.rs               # 플러그인 진입점 및 provider 등록
│   ├── lexer.rs             # 공용 렉서
│   ├── lang.rs              # 키워드 / 타입 / 내장 함수 / 라이브 템플릿
│   └── features.rs          # 강조, 구조, 접기, 완성, 진단
└── templates/               # 파일 템플릿
```

## 참고

OpenIDEA 플러그인 API는 현재 preview 단계입니다. 플러그인 자체는 `syntax`, `providers`, `hover`, `diagnostics` 내보내기만 사용합니다. 언어 서버는 외부 프로그램이므로 시작 전에 고위험 `process:` 권한이 요청되며, 거부해도 기본 제공 기능은 그대로 동작합니다.
