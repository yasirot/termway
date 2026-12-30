# 開発

設計判断は [DESIGN.md](DESIGN.md)、計測結果は [BENCHMARK.md](BENCHMARK.md) にまとめています。

## テスト

```sh
cargo test          # ユニットテスト（pty を使うテストも含む。コンポジターは不要）
scripts/e2e.sh      # 実際の sway と foot を使う検証（i3・xterm・Xwayland も必要）
```

`scripts/e2e.sh` は、次の項目を検証します。

- 全 Phase、リサイズ、HiDPI、終了経路
- WezTerm モデル、0.38 以前の kitty のモデル
- ページスクロール、ポインタを重ねたままのスクロール
- 入れ子の sway、`--sway-config` のデスクトップ、`--x11` の i3

## 計測

`scripts/bench.sh` は、4 つの Phase と各シナリオを計測し、結果を `target/bench/summary.md`（`OUT` で変更可）に書きます。

```sh
OUT=target/bench/default scripts/bench.sh
OUT=target/bench/aligned APP="foot -o font=monospace:pixelsize=15 -o line-height=21px -o letter-spacing=1px" scripts/bench.sh
OUT=target/bench/throttled THROTTLE_KBPS=2560 SCENARIOS="typing scroll pagescroll" scripts/bench.sh
# 200% 表示の WezTerm を最大化した大きさ。スクロールの最適化の有無を比べる
OUT=target/bench/hidpi COLS=190 ROWS=45 CELL=20x42 PHASES=4 SCENARIOS="scroll pagescroll" scripts/bench.sh
OUT=target/bench/hidpi_off COLS=190 ROWS=45 CELL=20x42 PHASES=4 SCENARIOS="scroll pagescroll" scripts/bench.sh --no-scroll-copy
```

| シナリオ | 内容 |
|---|---|
| `static` | 静止 |
| `typing` | 10 文字/秒の入力 |
| `scroll` | `ls -R /usr` を流し続ける |
| `pagescroll` | less で 1 行ずつ、毎秒 30 行 |

環境変数 `COLS`/`ROWS`/`CELL` で端末の大きさを変えられます。`bench.sh` の引数は termway にそのまま渡します。

### 計測用のツール

- `fake-term` は pty 上で Ghostty の代わりをする計測用のハーネスです。`fake-term --help` で使い方を表示します。
  - 起動時の問い合わせに応答する（応答しない・不正な応答をするモードもある）
  - 入力シナリオを流し、termway の出力バイトを数える
  - 回線速度を制限する
  - `--decode` で端末モデルを動かし、プロトコル違反を検出する。画面のスナップショットも保存できる
  - 既定では XTVERSION に Ghostty 1.3.1 として応答し、`--decode` では、32 KiB を超える zlib 画像を Ghostty 1.3 が落ちる入力としてエラーにする
  - `--emulate wezterm` で、WezTerm の画像の扱いを再現し、XTVERSION に WezTerm として応答する
  - `--emulate kitty-old` で、0.38 以前の kitty の画像の消し方を再現し、XTVERSION に kitty 0.32.2 として応答する
- `scripts/analyze_stream.py` は、`fake-term --dump-output` で保存した出力を、コマンドの種類ごとに分類します。
- `examples/zbench.rs` は、実フレームを使った zlib の圧縮レベルとバックエンドの比較です。

## リリース

`Cargo.toml` の `version` を上げて `Cargo.lock` に反映し、main に入れてから、同じ番号のタグを push します。

```sh
git tag v0.2.0
git push origin v0.2.0
```

`.github/workflows/release.yml` が、x86_64 と aarch64 のそれぞれでテストとビルドを行い、バイナリとチェックサムを付けたリリースを公開します。GitHub の画面でタグとリリースを作った場合は、そのリリースにバイナリを付けます。タグと `Cargo.toml` の番号が違うと失敗します。

手元で同じ配布物を作るには、`scripts/package.sh` を使います（出力は `target/dist/`）。

- **glibc 2.34 より新しいものを要求するバイナリは、`package.sh` がエラーにします。** リンカーに GNU ld を使うと、なくても動くはずの新しいシンボルまで必須になり、古いディストリビューションで起動しなくなるので、Rust に付属の LLD を使います。
- **musl で静的リンクしない理由**: CPU 使用率が大きく上がるためです。282×60 セルの Phase 4 を 4 コアの VM で 5 秒ずつ 2 回測ると、ページスクロールで約 22% が約 71% に、`ls -R` の連続で約 42% が約 75% になりました（2026-12）。
- 配布物には、リンクしているクレートのライセンス文（`THIRD-PARTY-LICENSES.txt`）も入れます。`scripts/third_party_licenses.py` が作ります。

## ソースの構成

| ファイル | 役割 |
|---|---|
| `src/app.rs` | メインループ（poll、キャプチャ、入力、リサイズ、後始末） |
| `src/render.rs` | Phase 1〜4 の描画戦略と、端末側の表示モデル |
| `src/render/region.rs` / `src/scroll.rs` | スクロールの最適化（範囲の管理 / 行ハッシュによるずれの検出） |
| `src/par.rs` / `src/zlib.rs` | スレッドでの分割 / zlib（大きな入力は分割して並列に圧縮） |
| `src/kitty.rs` / `src/vt.rs` / `src/base64.rs` | Kitty graphics と VT の出力 |
| `src/png.rs` | 大きな画像を Ghostty に送るための PNG の組み立て |
| `src/geom.rs` | 矩形、damage のセル境界への拡張と結合、タイル分割 |
| `src/lru.rs` | ピン留めつき LRU |
| `src/frame.rs` | shm から RGB への変換、切り出し、半解像度化、単色判定 |
| `src/wl.rs` | screencopy、仮想キーボード/ポインタ、output-management |
| `src/compositor.rs` | sway/cage の起動と専用 runtime dir |
| `src/term.rs` / `src/input.rs` / `src/keymap.rs` | raw モードとハンドシェイク / 入力の解析 / XKB キーマップ |
| `src/writer.rs` / `src/signals.rs` / `src/stats.rs` / `src/log.rs` / `src/cli.rs` | 出力スレッド、シグナル、統計、ログ、引数 |
| `src/sim.rs` | テストと計測に使う端末モデル |
| `src/bin/fake-term.rs` | 計測と E2E 用の疑似端末 |
