# 反響井戸 · Echo Well

落ちてくる2石を入れ替え、同じ形で違う形を1個挟む落ちものパズルです。「○ △ ○」は消えますが「○ ○ ○」は残ります。今すぐ消すか、中央の石を残して次の組で縦横の連鎖を狙うかを選べます。

![14組を固定して2連鎖、220点になった実際のゲーム画面](docs/gameplay.png)

## 遊ぶ

**Linux x86_64 配布版:** [配布アーカイブ](dist/echo-well-1.0.0-linux-x86_64.tar.gz)を展開し、中の `./play.sh` を実行してください。ローカルサーバーと Godot が一緒に起動します。インターネット接続やツールのインストールは不要です。

**ソースから:** Rust / Cargo と Godot 4.5.1 を用意して、リポジトリのルートで次を実行します。Godot が PATH にない場合は `GODOT=/absolute/path/to/godot ./play.sh` と指定できます。

```sh
./play.sh
```

Enter で開始、← → で移動、↑ で上下入替、↓ で1段落下、Space で即時落下、P で休止します。詳しくは[遊び方](docs/PLAY.md)を参照してください。

## ヘッドレスで遊ぶ・検証する

```sh
cargo build --release --locked
target/release/echo-well scenario scenarios/cascade.json
target/release/echo-well replay scenarios/cascade-replay.json
target/release/echo-well batch search 10000 32 160 3
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
./play.sh --headless --script res://smoke.gd
./play.sh --headless --script res://ui_smoke.gd
```

Rust 単体で全ゲーム規則とシミュレーションが動きます。Godot とエージェントは同じ操作・状態・事象を使い、実時間とゲーム内の tick は独立しています。[通信と操作例](docs/protocol.md)に、標準入出力・WebSocket・合法手・保存と復元をまとめました。

## 何を比較して決めたか

[ゲーム設計](docs/design.md)にルールの候補、採用理由、ECS の責務と不変条件を記録しました。[バランス評価](docs/evaluation.md)では、2〜4種類の石を無作為・貪欲・1組先読みの3方策で比較しました。1,728局の結果を基に、連鎖を仕込む余地と無作為に置いたときの生存を両立する3種類を標準にしました。[集計値](docs/evaluation.json)は再実行・照合できます。

## 開発環境と配布

検証環境は Arch Linux x86_64、Rust / Cargo 1.100.0、[Bevy ECS 0.16.1](https://docs.rs/bevy_ecs/0.16.1/bevy_ecs/)（std のみ）、[Godot 4.5.1](https://github.com/godotengine/godot-builds/releases/tag/4.5.1-stable)です。ゲーム本体には Bevy のウィンドウ・音声・レンダラーをリンクしません。依存バージョンは [Cargo.lock](Cargo.lock) に固定しています。Godot 側は[公式の WebSocketPeer](https://docs.godotengine.org/en/4.5/tutorials/networking/websocket.html) でローカルサーバーへ接続します。

配布版の作成には Linux x86_64、Rust、Bash、Python 3、curl、unzip、tar、GNU coreutils を使います。ソースからの評価スクリプトには Python 3.10 以上を使います。

```sh
./scripts/package-linux.sh
(cd dist && sha256sum -c echo-well-1.0.0-linux-x86_64.tar.gz.sha256)
```

配布スクリプトは公式リリースの SHA-512 と照合した Godot 実行ファイル、Rust ゲーム本体、画面・説明・ライセンスをまとめます。汎用の公式 Godot 実行ファイルを同梱するため、個別のエクスポートテンプレートは不要です。成果物自体はローカルに出力します。ゲームのコードは [MIT](LICENSE)、フォントの出所と条件は [NOTICE](frontend/type/NOTICE.txt) と [OFL](frontend/type/OFL.txt) にあります。

[検証した範囲と残る課題](docs/validation.md) · [開発を引き継ぐ手順](AGENTS.md)
