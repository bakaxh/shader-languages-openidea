# OpenIDEA용 Shader Languages 지원

[English](README.md) | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | 한국어

[OpenIDEA](https://github.com/l0ng-ai/openidea)에 GLSL, HLSL, WGSL, Metal 언어 지원을 제공하는 플러그인입니다.

## 기능

- **파일 인식**: `.glsl` / `.vert` / `.frag` / `.geom` / `.comp` 등의 GLSL 확장자, `.hlsl` / `.hlsli` / `.fx` 등의 HLSL 확장자, `.wgsl` / `.wgslinc`, Metal `.metal` / `.msl`
- **구문 강조**: 키워드, 타입, 내장 함수, 내장 변수, 숫자, 문자열, 주석, 문서 주석, 전처리기 지시문
- **구조 보기 및 접기**: 함수, 구조체, 상수, 변수; 중괄호 접기, 여러 줄 주석 접기, 지시문 줄 접기
- **코드 완성**: 언어 키워드 / 타입 / 내장 함수, 현재 파일의 로컬 심볼, 셰이더 라이브 템플릿(`vmain`, `fmain`, `vsmain`, `psmain`, `vs_main`, `fs_main`, `cbuffer` 등)
- **호버 정보**: 키워드, 타입, 내장 함수에 대한 간단한 설명
- **정의로 이동**: 현재 파일 내 심볼로 이동
- **진단**: 괄호 불일치, 닫히지 않은 괄호, 닫히지 않은 블록 주석과 문자열
- **파일 템플릿**: GLSL 정점 / 조각, HLSL 정점 / 픽셀, WGSL 셰이더 모듈, Metal 컴퓨트 셰이더
- **파일 아이콘**: GLSL / HLSL / WGSL / Metal 소스 파일에 SVG 아이콘 표시
- **언어 서버**: 언어별 전용 서버와 OpenIDEA 기본 전환 기능 제공; `shader-language-server`는 IDE 내 설치가 가능하며 GLSL / HLSL / WGSL의 대체 서버로 사용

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

### 언어 서버 원클릭 설치

```powershell
./scripts/install-language-server.ps1
```

```bash
bash scripts/install-language-server.sh
```

스크립트는 GitHub Releases에서 `shader-language-server` 2.0.0 빌드 바이너리를 다운로드해 `PATH`에 배치합니다. Rust 도구 체인은 필요하지 않습니다.

OpenIDEA에서는 Search Everywhere에서 **Shader Languages: Install Language Server**를 실행한 뒤 플랫폼을 선택합니다. Windows에서는 플러그인이 바이너리를 전용 디렉터리에 다운로드하고 실행 가능하게 만든 뒤 절대 경로를 표시합니다. **Settings › Languages & Frameworks › Language Servers**에서 `shader-language-server-glsl` / `-hlsl` / `-wgsl`의 실행 파일 항목에 해당 경로를 설정하고 `process:shader-language-server` 권한을 승인한 뒤 플러그인을 다시 로드하세요. 실패 시 알림에 **다시 시도**, **가이드 URL 복사**, **가이드 열기** 버튼이 표시됩니다.

Linux에서는 플러그인 API가 파일을 소유자 전용(`0600`)으로만 쓸 수 있고 실행 비트를 설정할 방법이 없으므로, IDE 안에서 내려받은 바이너리는 실행할 수 없습니다. 명령은 바이너리를 받아 위치를 알려 주지만, 설치 성공이라고 보고하지 않고 **수동 단계 필요**로 표시합니다. 파일을 옮긴 뒤 설정을 마치세요.

```bash
install -m 755 "<알림에 표시된 경로>" ~/.cargo/bin/shader-language-server
```

그다음 같은 설정 페이지에서 `~/.cargo/bin/shader-language-server`를 실행 파일로 지정하세요. `scripts/install-language-server.sh`를 쓰면 다운로드, `chmod`, `--version` 확인을 한 번에 처리합니다.

OpenIDEA의 `Settings › Plugins`에서 플러그인을 다시 로드하세요.

## 언어 서버와 전환

각 언어는 전용 서버를 우선 사용하며, 설치되지 않았으면 `shader-language-server`로 대체됩니다.

| 언어 | 우선 | 대체 |
| --- | --- | --- |
| GLSL | `glsl_analyzer` | `shader-language-server-glsl` |
| HLSL | `hlsl-lsp` | `shader-language-server-hlsl` |
| WGSL | `wgsl-analyzer` | `shader-language-server-wgsl` |
| Metal | `metal-analyzer` | `metal-lsp` |

**Settings › Languages & Frameworks › Language Servers**의 각 그룹에서 **Automatic**, 특정 서버, **None** 중 하나를 선택할 수 있습니다. GLSL 대체 서버는 `--config '{"glsl":{"targetClient":"OpenGL450"}}'`를 사용하므로 Vulkan 기본값에서 발생하는 `'non-opaque uniforms outside a block'` 오류가 없습니다. Vulkan 대상이라면 시작 인자의 `targetClient`를 변경하세요.

전체 디렉터리를 플러그인 패키지로 배포할 수도 있습니다. `dist/plugin.wasm`은 `openidea-plugin build`가 생성합니다.

## 프로젝트 구조

```text
ShaderLanguages/
├── plugin.toml              # 플러그인 매니페스트
├── Cargo.toml               # Rust 플러그인 crate
├── languages/               # 네 언어의 definitions
├── src/
│   ├── lib.rs               # 플러그인 진입점 및 provider 등록
│   ├── lexer.rs             # 공용 렉서
│   ├── lang.rs              # 키워드 / 타입 / 내장 함수 / 라이브 템플릿
│   └── features.rs          # 강조, 구조, 접기, 완성, 진단
├── templates/               # 파일 템플릿
└── scripts/                 # 언어 서버 설치 스크립트
```

## 참고

OpenIDEA 플러그인 API는 현재 preview 단계입니다. 플러그인 자체는 `syntax`, `providers`, `hover`, `diagnostics` 내보내기만 사용합니다. 언어 서버는 외부 프로그램이므로 시작 전에 고위험 `process:` 권한이 요청되며, 거부해도 기본 제공 기능은 그대로 동작합니다.
