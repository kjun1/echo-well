# Echo Well · 反響井戸

Echo Well は、石の置き場所だけでなく、**次の対局でどんな置き方を有利にするか**も自分で選ぶ、落ちものパズルのデッキビルド・ローグライクを目指しています。ラン（一続きの挑戦）の途中で集めるのは、盤面に働く規則や能力です。同じ盤面と次の組でも、育てたビルドによって残したい石や狙いたい配置が変わるゲームを作ります。「デッキ」は規則の組み合わせを指し、カードや手札の形式はまだ決めていません。[開発方針と検討中の選択肢（Discussion #13）](https://github.com/kjun1/echo-well/discussions/13)

## 今遊べる「反響井戸」

[配布中の初期アルファ](https://github.com/kjun1/echo-well/releases/tag/v1.0.0-alpha.1)では、1局のスコアを競います。落ちてくる縦2石を動かし、同じ形の石で違う形を1個挟みます。「○ △ ○」は消え、「○ ○ ○」は残ります。今すぐ消すか、中央の石を残して次の組で連鎖を狙うかを選べます。ランを通じて能力や報酬を選ぶ機能はまだありません。現行の反響ルール（`echo-well/1`）は、新しいビルドと遊び方を比べる基準として残します。

![14組を置き、2連鎖で220点になったゲーム画面](docs/gameplay.png)

## 遊ぶ

**[Releases から Linux x86_64 版をダウンロード](https://github.com/kjun1/echo-well/releases)**。プレリリースのアーカイブと同名のチェックサムを取得して照合し、アーカイブを展開してください。中の `./play.sh` でゲームが起動します。Godot とヘッドレス CLI は同梱しています。

Enter で開始、← → で移動、↑ で上下入替、↓ で1段落下、Space で即時落下、P で休止です。[遊び方と動作環境](docs/PLAY.md)

## ソースから実行する

Linux の検証環境は Rust / Cargo 1.100.0、Godot 4.5.1 です。ヘッドレスでの実行に Godot は不要です。

```sh
cargo build --release --locked
target/release/echo-well scenario scenarios/cascade.json
target/release/echo-well batch search 10000 32 160 3
./play.sh
```

描画なしでも、Rust と Bevy ECS のランタイムだけで1局が完結します。Godot はローカル WebSocket 経由で操作を送り、返ってきた状態を描画します。CLI は同じ操作で盤面を取得し、シードと操作履歴から局面を再現できます。[CLI・通信仕様](docs/protocol.md) に操作例があります。Godot が PATH にない場合は `GODOT=/absolute/path/to/godot ./play.sh` と指定してください。

## 検証

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
./play.sh --headless --script res://ui_smoke.gd
```

自動プレイヤーの比較はリリースビルド後に `python3 scripts/evaluate.py`（Python 3.10 以上）で再実行できます。[基準集計](tests/data/evaluation.json)には、無作為・貪欲・先読みの3方策と2〜4種類の石を組み合わせた結果があります。

## 開発に参加する

- [開発方針（Discussion #13）](https://github.com/kjun1/echo-well/discussions/13)：ゲームの狙いと未決事項を確認し、関連する議論をたどる。新しい案は [Discussions](https://github.com/kjun1/echo-well/discussions) で相談する。
- 新方針の根拠：[6作品・12軸の比較](https://github.com/kjun1/echo-well/discussions/14) · [概念モデルと既存実装](https://github.com/kjun1/echo-well/discussions/15) · [移行・評価の進め方](https://github.com/kjun1/echo-well/discussions/16)
- 初期アルファの記録：[ルールの採用理由](https://github.com/kjun1/echo-well/discussions/3) · [アーキテクチャ](https://github.com/kjun1/echo-well/discussions/4) · [1,728局のバランス評価](https://github.com/kjun1/echo-well/discussions/5) · [初期版の棚卸し](https://github.com/kjun1/echo-well/discussions/6)
- [Issues](https://github.com/kjun1/echo-well/issues)：再現できる不具合や、完了条件が決まった作業を確認・登録する。
- [Echo Well Project](https://github.com/users/kjun1/projects/2)：Issue の優先度と進み具合を見る。
- [開発ガイド](AGENTS.md)：変更の検証、Pull Request、タグからの配布手順を確認する。

ゲームのコードは [MIT](LICENSE)、同梱フォントは [SIL OFL 1.1](frontend/type/OFL.txt) です。[フォントの出所](frontend/type/NOTICE.txt)と、配布物内の各ライセンスを参照してください。
