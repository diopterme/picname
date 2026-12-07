<h1 align="center">picname</h1>

<p align="center">
  사진·영상 파일 이름을 촬영 날짜·제조사·모델로 바꾸는 도구
</p>

<p align="center">
  <a href="https://github.com/diopterme/picname/releases/latest"><img src="https://img.shields.io/github/v/release/diopterme/picname" alt="최신 버전"></a>
  <a href="https://github.com/diopterme/picname/releases"><img src="https://img.shields.io/github/downloads/diopterme/picname/total" alt="내려받기 수"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/diopterme/picname" alt="라이선스: MIT"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey" alt="플랫폼: macOS | Linux | Windows">
</p>

```
DSC1142-HDR.arw  →  20231022_210440_SONY_ILCE-7RM4_1142-HDR.arw
```

카메라가 붙이는 `DSC1142` 같은 이름은 언제, 어떤 카메라로 찍었는지 알려주지 않고, 번호가 한 바퀴 돌면 겹칩니다. picname은 파일에 기록된 촬영 정보를 읽어 시간순으로 정렬되는 이름을 붙입니다.

- 바꾸기 전에 새 이름을 미리 보여주고, 바꾼 뒤에도 되돌릴 수 있습니다.
- 기존 파일을 덮어쓰지 않고, RAW와 JPG, 보정 파일의 짝을 유지합니다.
- 인터넷이나 ExifTool 같은 다른 프로그램 없이 동작합니다.

## 목차

- [설치](#설치)
- [사용법](#사용법)
- [이름 형식](#이름-형식)
- [동작 방식](#동작-방식)
- [지원 파일](#지원-파일)
- [기여](#기여)
- [라이선스](#라이선스)

## 설치

### Homebrew (macOS, Linux)

[Homebrew](https://brew.sh)가 있으면 이 방법을 권장합니다. zsh 자동완성도 함께 설치됩니다.

```sh
brew install diopterme/tap/picname
```

### 직접 내려받기 (macOS, Linux)

아래에서 컴퓨터에 맞는 파일 이름을 고릅니다.

| 컴퓨터 | 파일 이름 |
|---|---|
| Mac (Apple Silicon) | `picname-macos-apple-silicon.tar.gz` |
| Mac (Intel) | `picname-macos-intel.tar.gz` |
| Linux (x64) | `picname-linux-x64.tar.gz` |
| Linux (ARM64) | `picname-linux-arm64.tar.gz` |

첫 줄의 파일 이름을 고른 것으로 바꿔 실행합니다.

```sh
curl -fL https://github.com/diopterme/picname/releases/latest/download/picname-macos-apple-silicon.tar.gz | tar xz picname
sudo mkdir -p /usr/local/bin
sudo mv picname /usr/local/bin/
```

브라우저로 받은 파일을 macOS가 막으면, 압축을 푼 폴더에서 `xattr -d com.apple.quarantine picname`을 한 번 실행합니다.

### 직접 내려받기 (Windows x64)

PowerShell에서 실행합니다.

```powershell
curl.exe -fLo picname.zip https://github.com/diopterme/picname/releases/latest/download/picname-windows-x64.zip
tar -xf picname.zip -C "$env:LOCALAPPDATA\Microsoft\WindowsApps" picname.exe
```

### 소스에서 설치

최신 안정 버전의 [Rust](https://rustup.rs)가 필요합니다.

```sh
cargo install --locked --git https://github.com/diopterme/picname
```

### 업데이트와 삭제

| 설치 방법 | 업데이트 | 삭제 |
|---|---|---|
| Homebrew | `brew upgrade picname` | `brew uninstall picname` |
| 직접 내려받기 | 설치 명령을 다시 실행 | 설치한 `picname` 파일을 삭제 |
| 소스 | 설치 명령을 다시 실행 | `cargo uninstall picname` |

설정(`~/.config/picname`)과 되돌리기 기록(`~/.picname`)은 남습니다. 필요 없으면 직접 지웁니다.

## 사용법

### CLI

폴더를 지정하면 바뀔 이름을 보여줍니다. `y`를 입력하고 Enter를 눌러야 실제로 바뀝니다.

```console
$ picname 사진폴더
3개 파일의 정보를 읽는 중...
  DSC1142.arw  →  20231022_210440_SONY_ILCE-7RM4_1142.arw
  DSC1142.xmp  →  20231022_210440_SONY_ILCE-7RM4_1142.xmp
  DSC1142-HDR.tif  →  20231022_210440_SONY_ILCE-7RM4_1142-HDR.tif
  DSC1143.arw  →  20231022_210512_SONY_ILCE-7RM4_1143.arw

총 4개 파일의 이름을 바꿉니다.
진행할까요? [y/N] y
완료: 3묶음 변경, 실패 0건
되돌리려면: picname undo
```

마지막 실행을 되돌립니다. 반복하면 그 이전 실행도 차례로 되돌립니다.

```sh
picname undo
```

### 옵션

폴더나 파일을 생략하면 현재 폴더를 처리합니다. 전체 도움말은 `picname --help`로 봅니다.

| 옵션 | 설명 | 예 |
|---|---|---|
| `-r`, `--recursive` | 하위 폴더까지 처리 | `picname -r 사진폴더` |
| `-y`, `--yes` | 미리보기 없이 바로 실행 | `picname -y 사진폴더` |
| `--only <EXTS>` | 이 확장자만 처리 | `picname --only arw,dng 사진폴더` |
| `--exclude <EXTS>` | 이 확장자는 빼고 처리 | `picname --exclude mov,mp4 사진폴더` |
| `--format <FORMAT>` | 이번만 쓸 이름 형식 | `picname --format "{date}_{number}" 사진폴더` |

이름이 `undo`나 `config`인 폴더는 `picname ./undo`처럼 지정합니다.

### zsh 자동완성

Homebrew로 설치하지 않았다면 [`completions/_picname`](completions/_picname)을 `$fpath`에 있는 폴더로 복사하고 터미널을 새로 엽니다.

## 이름 형식

기본 형식은 `{date}_{make}_{model}_{number}`입니다.

| 항목 | 들어가는 값 | 필수 |
|---|---|---|
| `{date}` | 촬영 날짜와 시각. 예: `20231022_210440` | 예 |
| `{make}` | 제조사. 예: `SONY` | 아니요 |
| `{model}` | 모델. 예: `ILCE-7RM4` | 아니요 |
| `{number}` | 원래 번호와 편집 표시. 예: `1142-HDR` | 예 |

```sh
# 기본 형식으로 저장
picname config format "{date}_{model}_{number}"

# 지금 형식 보기
picname config format
```

- 항목의 순서는 자유입니다. 항목 사이에는 `_`, `-`, 공백 중 하나를 넣으며, 다른 글자는 넣을 수 없습니다.
- 형식을 바꾸고 다시 실행하면 이미 바꾼 파일도 새 형식으로 바뀝니다.
- 설정은 `~/.config/picname/config.toml`에 저장됩니다. `XDG_CONFIG_HOME`이 있으면 그 아래에 저장됩니다.

## 동작 방식

- **짝 유지:** 이름이 같은 RAW, JPG, 보정 파일(`.xmp`, `.acr`, `.psd`)은 촬영 정보가 같으면 함께 바뀝니다.
- **이름이 겹칠 때:** 번호 뒤에 `_001`, `_002`를 붙입니다.
- **촬영 날짜가 없을 때:** 날짜 자리에 `UnknownDate`를 넣습니다.
- **읽을 수 없는 파일:** 건너뛰고 알려줍니다.
- **영상 시각:** 시간대 정보가 없으면 실행하는 컴퓨터의 시간대로 계산합니다.
- **되돌리기 기록:** `~/.picname/history`에 저장됩니다. 폴더가 연결되어 있지 않거나 파일을 찾을 수 없으면 나머지만 되돌리고 기록을 남깁니다. 직접 지운 파일이라면 `-y` 없이 `picname undo`를 실행해 기록을 지울 수 있습니다.

## 지원 파일

| 종류 | 확장자 |
|---|---|
| RAW | `arw` `dng` `cr2` `cr3` `nef` `raf` `rw2` `orf` |
| 사진 | `heic` `hif` `jpg` `jpeg` `tif` `tiff` `png` |
| 영상 | `mov` `mp4` `m4v` `mkv` |

## 기여

질문, 버그 신고, 제안은 [이슈](https://github.com/diopterme/picname/issues)에 남겨 주세요. 버그를 신고할 때는 운영체제, `picname --version` 결과, 카메라 모델, 파일 확장자를 함께 적어 주세요.

풀 리퀘스트도 환영합니다. 보내기 전에 아래 검사를 통과하는지 확인해 주세요.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 라이선스

[MIT](LICENSE) © 2026 diopterme

---

<p align="center">
  <a href="https://www.diopter.me">diopter.me</a> 가 퇴근하고 만들었습니다<br>
  <a href="https://www.diopter.me">홈페이지</a> · <a href="https://www.youtube.com/@diopterme">YouTube</a> · <a href="https://www.instagram.com/diopter.me">Instagram</a>
</p>
