# 使い方の詳細

インストールと基本の使い方は [README](../README.md) にあります。ここでは、`termway` を PATH の通った場所に置いたものとします。

- [起動と終了](#起動と終了)
- [アプリごとの注意](#アプリごとの注意)
- [端末ごとの注意](#端末ごとの注意)
- [sway のデスクトップを使う（`--sway-config`）](#sway-のデスクトップを使う--sway-config)
- [X11 のウィンドウマネージャーを使う（`--x11`、i3 など）](#x11-のウィンドウマネージャーを使う--x11i3-など)
- [distrobox で使う](#distrobox-で使う)
- [オプション一覧](#オプション一覧)
- [既知の制約](#既知の制約)

## 起動と終了

```sh
termway                                        # foot を起動
termway -- foot -e htop                        # -- の後ろが sway 内で起動するコマンド
termway --stats s.jsonl --log t.log            # 統計とログをファイルに残す
termway --attach wayland-1                     # 動いているコンポジターを表示する
```

- **終了キー**: 既定は ESC です。ESC をアプリに送りたい場合は `--quit-key ctrl-]` を指定します。
- **そのほかの終了**: SIGINT/SIGTERM/SIGHUP や、アプリの終了でも終わります。どの場合も、端末の画像を削除し、代替画面から戻り、tty の設定を復元します。
- **アプリが終了したとき**: 終了コードをログに出します。失敗した場合やウィンドウを開かずに終わった場合は、アプリの出力の末尾も警告として出します。
- **既存のコンポジターを使う（`--attach`）**: `$XDG_RUNTIME_DIR` からの相対名か、ソケットのパスを指定します。この場合、アプリは起動しません。
- **リサイズ**: 端末のサイズを変えると追従します（出力解像度を変え、キャッシュを捨てて全画面を再送）。

## アプリごとの注意

### foot

foot のセルを端末のセルに揃えると、タイルキャッシュがほぼ全部当たります。揃っていないと、スクロールのたびに異なるタイルが大量に生まれます（[計測結果](BENCHMARK.md#考察)）。9×21px の場合の例:

```sh
termway -- foot -o font=monospace:pixelsize=15 -o line-height=21px -o letter-spacing=1px
```

`pixelsize=15` だけではセル幅が 8px になるため、`letter-spacing=1px` で 9px にしています。ほかのセルサイズの場合は、`--dump-frame` で出力したフレームを見て調整してください。

### Firefox などの単一インスタンスのアプリ

同じプロファイルの Firefox がすでに動いていると、新しいウィンドウはそちらに開き、起動したプロセスはすぐ終了します（termway も終わり、ログに `exited without opening a window` と出ます）。D-Bus のセッションバスを共有するので、別の termway セッションで動いている Firefox も対象です。別のプロファイルで起動してください。

```sh
mkdir -p ~/.cache/termway-firefox
termway -- firefox --new-instance --profile ~/.cache/termway-firefox
```

## 端末ごとの注意

### HiDPI の端末

セルが大きい端末（例: Windows の 200% 表示の WezTerm）では、出力のスケールを自動で上げます（`--scale`）。アプリの文字が端末の文字と同じくらいの大きさになります。

### WezTerm

XTVERSION で WezTerm と分かれば、自動で WezTerm 用の出力に切り替えます。Windows の `ssh.exe` 経由などで判別できないときは、`--graphics-compat wezterm` を指定してください（ログに `graphics compat` の行が出ます）。

専用の出力が必要なのは、WezTerm の Kitty graphics が削除の一部を実装しておらず、同じ画像の配置の扱いも仕様と異なるためです。また、配置 ID つきの画像があるセルに別の画像を置くと、その画像がセルの中で複製され、繰り返すと指数的に増えて WezTerm が応答しなくなり落ちます。WezTerm 用の出力は、そのような置き方をしません（[DESIGN.md](DESIGN.md#wezterm-互換モード--graphics-compat)）。

### kitty

XTVERSION で 0.38 以前の kitty と分かれば、キャッシュしたタイルに画面に出ない配置を付けます。ログに `kitty before 0.39` の行が出ます。これらの kitty では、画像を 1 つ消すと、画面に出ていないほかの画像まで消えるためです。付けないと、画面の一部に古い色が残ります（[DESIGN.md](DESIGN.md#kitty-038-以前-配置のない画像が消える)）。0.39 以降の kitty では不要です。

### Ghostty

XTVERSION で Ghostty と分かれば、32 KiB を超える画像（半解像度の画像やスクロールの帯）は PNG で送ります。ログに `images over 32 KiB sent as PNG` の行が出ます。判別できないときは `--large-images png` を指定してください。

Ghostty 1.3 は、大きな zlib 圧縮の画像を展開するときに落ちることがあるためです。Ghostty が使う Zig 0.15 の標準ライブラリの不具合で、main では修正済みですが、まだリリースされていません。Ghostty は PNG を別の展開器（wuffs）で読むので、この不具合に当たりません（[DESIGN.md](DESIGN.md#ghostty-13-大きな画像は-png-で送る--large-images)）。

## sway のデスクトップを使う（`--sway-config`）

`--sway-config` で自分の sway の設定を読み込ませると、sway のデスクトップ（複数のウィンドウ、タイル分割、バー）を端末の中で使えます。termway が起動する sway に設定を足すだけなので、sway を入れ子にしません。

```sh
termway --quit-key ctrl-] --sway-config ~/.config/sway/termway.conf
```

設定の例（`~/.config/sway/termway.conf`）:

```
# Windows キー（Super）は Windows に取られて端末に届かないので、Alt を使う
set $mod Mod1
output * bg #285577 solid_color
bindsym $mod+Return exec foot
bindsym $mod+Shift+q kill
bindsym $mod+Shift+e exit
bar {
    position top
    status_command while date +'%H:%M:%S'; do sleep 1; done
}
exec foot
```

- **`--` の後ろにコマンドを書かなければ、termway はアプリを起動しません**（設定の `exec` で起動します）。セッションは sway の終了（上の例では Alt+Shift+e）か、終了キーで終わります。foot を閉じても終わりません。コマンドを書いた場合は、そのアプリが終わるとセッションも終わります。
- **sway の既定の設定（`/etc/sway/config`）も `~/.config/sway/config` も読み込みません。** 使うのは termway の既定の設定と、指定したファイルだけです。見た目（隙間や色）だけを書いたファイルを渡すと、`exec` もキー割り当てもないので、画面は真っ黒のままです。5 秒たってもウィンドウが 1 つも開かなければ、ログに `no window has opened` と出ます。見た目の設定を別のファイルに分けたいときは、上の例のようなデスクトップ用の設定の最後で `include ~/.config/sway/config` のように読み込んでください。
- 設定は termway の既定（枠なし、Xwayland 無効、ポインタを隠すなど）のあとに読み込むので、設定ファイルの値が優先されます。ただし、出力の解像度とスケールは、接続したあとに termway が端末に合わせて設定し直します（`--scale`）。設定ファイルの `output` の `mode` と `scale` は反映されません。
- 設定の誤りは、ログに `sway config: Error on line …` と出ます（sway も画面の上に赤いバーを出します）。**sway の設定では、コメントは行を分けて書いてください。** 行末に `# …` を書くと、その行はまるごとエラーになります。
- 設定ファイルの中の相対パスの `include` は、その設定ファイルの場所から探します。
- `--compositor sway` のときだけ使えます。`--attach` とは併用できません。
- 既定の終了キー ESC は、Alt+キーとは区別されます（ESC の直後に文字が続けば Alt として扱う）。ただし vim などで ESC を使うなら `--quit-key ctrl-]` にしてください。
- Ubuntu の既定の `/etc/sway/config` は、壁紙（sway-backgrounds パッケージ）がないとエラーになり、$mod には Super キーを使います。上の例のような専用の設定を使ってください。

`-- sway -c FILE` で sway の中に sway を起動する（入れ子にする）こともできますが、おすすめしません。sway 1.11（wlroots 0.19）では、内側の sway の画面が、描き直すたびに表示と真っ黒を交互に繰り返します（[既知の制約](#既知の制約)）。また、内側の sway が合成した画面を外側の sway がもう一度合成するので、CPU も余計に使います。

## X11 のウィンドウマネージャーを使う（`--x11`、i3 など）

`--x11` を付けると、コマンド（既定は `i3`）を X11 のセッションとして動かします。termway が起動する sway の中で、X の画面全体を 1 つのウィンドウとして表示する Xwayland（rootful）を起動し、その上でコマンドを実行します。Xwayland は 24.1 以降が必要です（`-hidpi` を使うため）。Ubuntu 24.04 の Xwayland は 23.2 なので、`Unrecognized option: -hidpi` と出て起動に失敗します。

```sh
sudo apt install xwayland i3 xterm      # Debian / Ubuntu の例。i3 の中の端末には X11 のもの（xterm など）が必要
sudo dnf install xorg-x11-server-Xwayland i3 xterm     # Fedora の例
termway --quit-key ctrl-] --x11                        # ~/.config/i3/config（なければ i3 の既定）で i3 を起動
termway --quit-key ctrl-] --x11 -- i3 -c ~/i3-termway.conf
termway --quit-key ctrl-] --x11 -- openbox-session     # ほかの X11 のウィンドウマネージャーやデスクトップ
```

- **X の画面は、端末の物理ピクセルと同じ大きさです。** HiDPI の端末（スケール 2 や 1.5）でもくっきり描かれ、端末の大きさを変えると X の画面も追従します。
- X のアプリは画面のスケールを知らないので、文字の大きさは DPI で合わせます。termway は Xwayland に `96 × スケール` の DPI（スケール 2 なら 192）を伝えます。Xft や pango でフォントを描くアプリ（i3 のバー、`xterm -fa monospace -fs 10`、GTK、Qt、Firefox）は、その DPI に合わせて文字を大きくします。X の昔ながらのビットマップフォント（xterm の既定など）は小さいままです。DPI は起動時の値のままで、途中でスケールが変わっても変わりません。
- X のセッションには、termway が作った認証用の cookie（`XAUTHORITY`）を持つアプリだけが接続できます。同じサーバーのほかのユーザーが、画面を読んだりキー入力を送り込んだりすることはできません。
- セッションは、コマンド（i3）の終了で終わります。i3 の既定の設定では Alt+Shift+E を押し、上に出るバーの「Yes, exit i3」をクリックします。Xwayland も一緒に止まります。自分の i3 の設定がないと、初回は i3-config-wizard が設定を作るか尋ねます。
- コマンドの環境からは `WAYLAND_DISPLAY`、`SWAYSOCK`、`I3SOCK` を外し、`XDG_SESSION_TYPE=x11` にします。そうしないと、Wayland 対応のアプリ（foot など）が X の画面ではなく外側の sway に開き、i3 は sway の IPC ソケットを自分のものと取り違えて起動できません。
- **i3 のキー（$mod）には Alt（Mod1）を使ってください。** Windows キー（Super）は Windows や macOS に取られて端末に届きません。さらに端末によって、Alt と組み合わせたキーが届かないことがあります。
  - WezTerm は、既定で Alt+Enter を全画面の切り替えに使うので、i3 の既定の `$mod+Return`（端末を開く）が届きません。WezTerm の設定で `{ key = 'Enter', mods = 'ALT', action = wezterm.action.DisableDefaultAssignment }` を `keys` に足すか、i3 で別のキーに割り当ててください。WezTerm は Alt+Shift+Enter を Alt+Enter と同じバイトで送るので、termway からは Alt+Enter に見えます。
  - macOS の Ghostty は、既定では Option を Alt として送りません（Option+B は `∫` になる）。Ghostty の設定に `macos-option-as-alt = true` を足してください。Ghostty は Shift+Enter や Alt+Shift+Enter を区別して送るので、`$mod+Shift+Return` のような割り当ても使えます。
- sway は i3 の設定をほぼそのまま読めるので、i3 の設定を `--sway-config` に渡すだけでも、似たデスクトップになります（X のアプリは動きません）。

## distrobox で使う

Bluefin のように、ホストにパッケージを入れにくいディストリビューションでは、distrobox のコンテナの中にすべてを入れて使えます。termway の開発と計測も、この構成（Bluefin のホストと distrobox の Ubuntu コンテナ）で行っています。

```sh
distrobox create --name termway --image docker.io/library/ubuntu:24.04
distrobox enter termway
# ここから先は、コンテナの中で README のセットアップの手順を実行する
```

- **ソースからビルドするときは、コンテナの中でビルドしてください。** ホストの Rust でビルドしたバイナリは、ホストの glibc にリンクされるため、コンテナの中では動かないことがあります。
- SSH からは、`distrobox enter` でコンテナに入って実行します: `ssh -t server 'distrobox enter termway -- /path/to/termway/target/release/termway'`
- SSH が切れても、termway と sway とアプリは止まらずに残ります。distrobox を経由すると、SIGHUP も EOF も届かないためです（[attach_detach.md](attach_detach.md)）。
- **sway のデスクトップで X のアプリを 1 つずつ動かす（rootless の Xwayland、設定の `xwayland enable`）ことはできません。** コンテナ（rootless の podman）の中から見ると、ホストの `/tmp/.X11-unix` の持ち主が `nobody` になり、wlroots がその場所での Xwayland の起動を断るためです（`/tmp/.X11-unix not owned by root or us`）。X のアプリは `--x11` で使ってください。

## オプション一覧

`termway --help` でも確認できます。

### コンポジターと出力

| オプション | 既定 | 説明 |
|---|---|---|
| `--compositor sway\|cage` | sway | cage 0.1.5 は出力モード変更で落ちる（[既知の制約](#既知の制約)） |
| `--sway-config FILE` | | sway の設定に FILE を読み込む（バー、キー割り当て、隙間、`exec` など）。コマンドは省略でき、そのときはアプリを起動せず、sway の終了でセッションが終わる |
| `--x11` | | コマンド（既定は `i3`）を X11 のセッションとして、rootful の Xwayland の上で動かす |
| `--attach DISPLAY` | | 動いているコンポジターを使う（`WAYLAND_DISPLAY` の名前かソケットのパス）。コマンドは起動しない |
| `--output NAME` | 最初の出力 | 取り込む出力 |
| `--no-resize-output` | | 出力の解像度を端末に合わせて変えない |
| `--scale auto\|F` | auto | 出力のスケール（1〜4）。auto はセルの高さ ÷ 21px を 0.25 刻みに丸める（HiDPI の端末でアプリの文字が小さくならないように） |
| `--overlay-cursor` | | 取り込むフレームに、コンポジターのカーソルを含める |

### 描画と転送

| オプション | 既定 | 説明 |
|---|---|---|
| `--phase N` | 4 | 描画方式。1 全画面 / 2 damage 矩形 / 3 タイルキャッシュ / 4 タイル＋動いている間は半解像度＋スクロールは送信済みの画像をずらす |
| `--max-fps N` | 30 | キャプチャの上限。コンポジターは max(60, N) Hz で動かす |
| `--tile WxH` | 1x1 | タイルの大きさ（セル単位） |
| `--cache-mb N` | 128 | 端末側に置くタイル画像の予算（4B/px で見積もり） |
| `--zlib-level N` / `--tile-zlib-level N` | 6 / 1 | 大きな画像用 / タイル用の圧縮レベル（0 で無圧縮） |
| `--no-solid-fill` | | 単色タイルもセル背景ではなく画像で送る |
| `--lowres-threshold F` / `--refine-delay-ms N` | 0.05 / 200 | Phase 4 で「動いている」とみなす変化率 / 高画質化までの静止時間 |
| `--no-scroll-copy` | | Phase 4 のスクロールの最適化（送信済みの画像をずらして表示する）を使わない |
| `--threads N` | CPU 数（最大 8） | フレームの変換・ハッシュ・圧縮に使うスレッド数 |

### 端末と入力

| オプション | 既定 | 説明 |
|---|---|---|
| `--quit-key esc\|ctrl-]\|none` | esc | 終了キー |
| `--mouse auto\|pixels\|cells\|off` | auto | auto は、SGR-Pixels（1016）に対応していればピクセル座標を使う |
| `--status-line` | | 最下行を統計表示に使う（出力は 1 行分小さくなる） |
| `--graphics-compat auto\|kitty\|wezterm` | auto | 画像の配置と削除の方式。auto は XTVERSION の応答が WezTerm なら wezterm、それ以外は kitty（仕様どおり） |
| `--large-images auto\|zlib\|png` | auto | 32 KiB を超える画像の送り方。auto は XTVERSION の応答が Ghostty なら png、それ以外は zlib（RGB を zlib で圧縮） |
| `--no-sync` | | フレームを同期出力（DEC 2026）で囲まない |
| `--cell-size WxH` | | セルサイズの検出を飛ばす |
| `--skip-graphics-check` | | Kitty graphics の対応確認（`a=q`）を飛ばす |

### ログと調査

| オプション | 既定 | 説明 |
|---|---|---|
| `--log FILE` | 終了時に表示 | ログの出力先 |
| `-v` / `--verbose` | | DEBUG のログも出す（標準エラーが端末のときは、`--log` と一緒に使う） |
| `--stats FILE` | | 秒ごとの統計（JSON Lines） |
| `--compositor-log FILE` | | コンポジターの標準出力と標準エラー（既定では終了時に消え、古い部分は 8MiB を超えると捨てる） |
| `--dump-frame FILE` | | 終了時に、最後に取得したフレームを PPM で保存 |

## 既知の制約

### 端末

- **実機の Ghostty での確認は始めたばかりです。** 開発したサーバーに Ghostty がないためです。macOS の Ghostty から「遅い」「画像がところどころ欠け、そのうち落ちる」という報告がありました。画像が欠けることと落ちることは、Ghostty 1.3 の zlib 展開の不具合が原因だと特定し、大きな画像を PNG で送るようにしましたが、実機ではまだ確かめていません。代わりに、Kitty graphics の仕様に沿った端末モデル（`src/sim.rs`）と、pty 上の疑似端末（`fake-term`）で、表示がピクセル単位で一致することを確認しています。WezTerm 用の出力は、WezTerm のソースから作ったモデルで確認したものです。
  - 実機で確認が必要なもの: `d=c`/`d=q`/`d=y`/`d=z`/`d=R` の削除、同じ z の画像 ID 順、`c=`/`r=` による拡大、DEC 2026、SGR-Pixels の座標原点
  - 詳細は [DESIGN.md](DESIGN.md#16-未確認事項前提にしていないことまたは実機で確認が必要なこと)
- **Ghostty では、画面上の画像の数に比例して描画が重くなります。** Ghostty（1.3.1 と 2026-09 時点の main）は、配置 1 つごとに GPU のバッファを作って描画命令を出します。termway は文字のあるセルごとにタイルを 1 つ置くので、文字の多い画面では配置が千を超えます（190×50 セルの文章で約 1,600）。WezTerm は画像をまとめて描くので、この影響を受けません。対策は検討中です（[DESIGN.md](DESIGN.md#19-技術的負債今後)）。
- 端末側の画像メモリは推定値で管理しています（`--cache-mb`）。端末の上限（kitty と Ghostty の既定は 320MB）より十分小さくしてください。
- SIGKILL で終了した場合は、端末を復元できません（コンポジターは PDEATHSIG で終了します）。

### 入力とカーソル

- 既定の ESC 終了を使うと、ESC をアプリに送れません（vim などは `--quit-key ctrl-]` を使う）。
- 入力は従来型の端末エンコードを解析しています。
  - Ctrl+Shift+英字や Shift+Enter のように、従来型のエンコードでは区別されない組み合わせは、端末が区別して送る場合だけ届きます。区別して送る形式は、xterm の modifyOtherKeys 形式の `CSI 27;…~` と `CSI …u` で、Ghostty は Shift/Ctrl/Alt+Shift+Enter をこの形で送ります。termway から端末に拡張キーボードプロトコルを要求はしていません
  - キーは押下と同時に解放するため、キーリピートや長押しは再現できません
  - キーボード配列は US 固定です。US 配列にない文字（IME の確定文字列など）は、キーマップを動的に追加して送ります（Xwayland 無効のため X11 アプリは対象外）
- headless 出力にはハードウェアカーソルがないため、sway のポインタがフレームに描き込まれます。1 秒操作がないときとタイピング中は隠します。アプリが指定するカーソル形状は、端末側のポインタには反映されません。
- クリップボードの連携はありません。

### 描画性能

- 画面全体が大きく変わり続ける場合（`ls -R` を流し続けるなど）は CPU で律速します。Xeon E5-2640 v3 の 3800×1890px で約 16fps です。変換・ハッシュ・圧縮は並列化しましたが、sway の pixman 描画と screencopy のコピーにも 1 フレーム 40ms 前後かかります。
- スクロールの最適化は、縦方向のスクロールだけが対象です。範囲は画面の全幅のタイル行で、1 フレームのずれが範囲の高さの 1/4 を超える場合は、従来どおり半解像度で描きます。

### コンポジター

- `ext-image-copy-capture-v1` は sway 1.9（wlroots 0.17）にないため、wlr-screencopy だけを使います。
- **sway 1.11（wlroots 0.19）で sway を入れ子にすると、内側の画面が描き直すたびに真っ黒になります。** `-- sway -c FILE` で起動した内側の sway の画面が、描き直しのたびに「全部映る」と「完全に真っ黒」を交互に繰り返します（バーの時計があると 1 秒おきにちらつく）。termway が取得した時点で真っ黒で、termway の処理によらず起きます。原因は特定できていません（[DESIGN.md](DESIGN.md#19-技術的負債今後)）。`--sway-config` を使ってください。
- cage 0.1.5 は、出力モードを変えると assert で落ちます。`--compositor cage --no-resize-output` なら動きますが、1920×1080 固定になり、端末に合わせて切り取るか黒で埋めることになります。
- distrobox（rootless の podman）の中では、sway のデスクトップで X のアプリを 1 つずつ動かす（`xwayland enable`）ことはできません。詳しくは「[distrobox で使う](#distrobox-で使う)」を参照してください。
