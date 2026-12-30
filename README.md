# termway

SSH 先の Linux で動く Wayland GUI アプリを、手元の端末の中に描画する試作ツールです。端末は Kitty Graphics Protocol に対応している必要があり、Ghostty を想定しています。

私が必要に迫られて、Claude CodeとのVibeコーディングによって生み出されました。

![kitty の中で動く sway のデスクトップ。左に vim、右上に GTK アプリ、右下にシェル](docs/images/screenshot-sway.png)

kitty の 1 つのタブの中で、sway のデスクトップを動かしています。最下行は termway の統計表示（`--status-line`）です。

## 仕組み

![termway の仕組み。サーバーの sway が描いた画面から変化した部分だけを取り出し、SSH 越しに端末へ画像として送る](docs/images/how-it-works.svg)

sway をヘッドレス（画面なし）で起動し、wlr-screencopy で画面の変化した部分を取り込みます。それを Kitty graphics の画像にして、標準出力から端末に送ります。キーとマウスは標準入力で受け取り、仮想キーボードと仮想ポインタで sway に渡します。設計の詳細は [docs/DESIGN.md](docs/DESIGN.md) にあります。

## 転送量

2538×1260px（282×60 セル）の端末で foot を動かしたときの、端末への出力量です。

| 操作 | 毎フレーム全画面を圧縮して送る（`--phase 1`） | 既定（`--phase 4`） |
|---|---:|---:|
| 静止 | 470 KiB/s | **0 B/s** |
| タイピング（10 文字/秒） | 508 KiB/s | **2.8 KiB/s** |
| `ls -R /usr` を流し続ける | 5.63 MiB/s（18fps） | **2.21 MiB/s**（17fps） |

全画面を無圧縮で送る方式（Term.Everything）では、同じ大きさで約 244 MiB/s になる計算です。

この表は、並列化とスクロールの最適化を入れる前の計測で、再計測はまだです。最適化後の暫定値では、less で毎秒 30 行スクロールしたときに 610 KiB/s・29.4fps でした。計測条件とすべての結果は [docs/BENCHMARK.md](docs/BENCHMARK.md) にあります。

## 必要なもの

**サーバー**

- Linux。GPU と画面は不要です（sway が pixman でソフトウェア描画します）
- 環境変数 `XDG_RUNTIME_DIR`（systemd を使うディストリビューションなら、SSH でログインすると通常は設定されます）
- sway（1.9 と 1.11 で確認。`zwlr_screencopy_manager_v1` v2 以上と `zwlr_output_manager_v1` が必要）
- 表示したい Wayland アプリ（例: foot）
- ソースからビルドする場合は、Rust 1.82 以降と C のリンカー（gcc など）
- `--x11` を使う場合は、Xwayland 24.1 以降と X11 のウィンドウマネージャー（例: i3）。Ubuntu 24.04 の Xwayland は 23.2 なので使えません

**クライアント**

- Kitty Graphics Protocol に対応した端末（Ghostty を想定。kitty 0.32.2 で表示を確認。WezTerm 用の出力もあります。Sixel は不要）

## セットアップ

サーバーに sway と表示したいアプリを入れて、[Releases](https://github.com/yasirot/termway/releases) のビルド済みバイナリを置きます。

```sh
# 1. sway とアプリ（Debian / Ubuntu の例）
sudo apt update
sudo apt install --no-install-recommends sway foot curl ca-certificates

# 2. termway を PATH の通った場所に置く
VERSION=v0.1.0
NAME=termway-$VERSION-$(uname -m)-linux-gnu
curl -fL "https://github.com/yasirot/termway/releases/download/$VERSION/$NAME.tar.gz" | tar -xz
install -Dm755 "$NAME/termway" ~/.local/bin/termway
```

バイナリは x86_64 と aarch64 用で、glibc 2.34 以降（Ubuntu 22.04、Debian 12、Fedora 35 以降）で動きます。Alpine など musl のディストリビューションでは、ソースからビルドしてください。

### ソースからビルドする

```sh
# 1. ビルドに必要なもの（libwayland-dev は不要）
sudo apt install --no-install-recommends build-essential curl ca-certificates

# 2. Rust（Ubuntu 24.04 の apt 版は 1.82 より古いので、rustup で入れる）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"

# 3. ビルドして、PATH の通った場所に置く
cd /path/to/termway
cargo build --release
install -Dm755 target/release/termway ~/.local/bin/termway
```

### 補足

- 動作は、distrobox のコンテナの中の Ubuntu 24.04（sway 1.9）と Ubuntu 26.04（sway 1.11、Xwayland 24.1）で確認しています。ホストにパッケージを入れにくい場合は、[distrobox で使う](docs/USAGE.md#distrobox-で使う)を参照してください。
- Fedora では、sway とアプリは `sudo dnf install sway foot`、ビルドに必要なものは `sudo dnf install gcc rust cargo` で揃います。ただし、確かめたのはパッケージ名だけで、動作は確認していません。
- プロトコルの対応状況を手で確かめたいときは、`wayland-info`（wayland-utils パッケージ）が使えます。

## 使い方

手元の端末から、`-t` で tty を割り当てて実行します。

```sh
ssh -t server '~/.local/bin/termway'
```

サーバーのシェルからは、次のように使います。

```sh
termway                          # foot を起動（既定）
termway -- foot -e htop          # -- の後ろが起動するコマンド
termway --quit-key ctrl-]        # 終了キーを ESC から Ctrl+] に変える
termway --status-line            # 最下行に転送量・fps・ヒット率を表示
```

**終了は ESC です。** 既定では ESC がアプリに届かないので、vim などを使うときは `--quit-key ctrl-]` を付けてください。アプリの終了でも終わります。

デスクトップごと使うときは、次のようにします。

```sh
termway --quit-key ctrl-] --sway-config ~/.config/sway/termway.conf   # sway
termway --quit-key ctrl-] --x11                                       # i3（X11）
```

設定の例、foot・Firefox・WezTerm などでの注意点、オプションの一覧は [docs/USAGE.md](docs/USAGE.md) にあります。

## 主な制約

- **実機の Ghostty での確認は始めたばかりです。** 主に、Kitty graphics の仕様に沿った端末モデルで確認しています。
- Ghostty では、文字の多い画面ほど描画が重くなります。
- キーボード配列は US 固定です。キーリピートと長押しは再現できません。
- クリップボードの連携はありません。
- SSH の切断後に再接続して続きから使う機能はありません（[実装計画](docs/attach_detach.md)）。

すべての制約と詳細は [docs/USAGE.md](docs/USAGE.md#既知の制約) にあります。

## ドキュメント

| 文書 | 内容 |
|---|---|
| [docs/USAGE.md](docs/USAGE.md) | 使い方の詳細、オプションの一覧、既知の制約 |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | テストと計測の方法、リリースの手順、ソースの構成 |
| [docs/DESIGN.md](docs/DESIGN.md) | 設計判断の記録、サーバーと手元のヘルパーに分ける構成（Phase 5）のメモ |
| [docs/BENCHMARK.md](docs/BENCHMARK.md) | 計測の条件と結果 |
| [docs/attach_detach.md](docs/attach_detach.md) | アタッチ／デタッチの実装計画（未実装） |

## ライセンス

MIT License と Apache License 2.0 のどちらかを選んで使えます。条文は [LICENSE-MIT](LICENSE-MIT) と [LICENSE-APACHE](LICENSE-APACHE) にあります。
