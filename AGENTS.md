# Echo Well の開発ガイド

## 新しいビルドを設計するとき

[開発方針（Discussion #13）](https://github.com/kjun1/echo-well/discussions/13)を起点に、局面の判断とラン中の選択をつなげます。新しい能力を提案するときは、同じ盤面・同じ石の供給で、その能力を持つとどの手が有利になるかを例示してください。ビルドの比較では、盤面方策・供給・目標・開始時の解放条件をそろえ、どの規則を変えたかを記録します。

- 盤面の状態と1手の処理、効果の条件と適用順、ビルドが持つ規則を区別します。さらに、キャラクターの開始条件、ステージの目的、ラン内の持ち越し、ラン間の解放は、どの状態を誰がいつ変えるかで分けます。この区別はクレート分割や汎用DSLの導入を意味しません。
- 6列×12段・縦2石・上下入替・3石の共鳴は、現行ルールの組み合わせです。別のビルドでも必要な処理だけを共有します。反響を特定のキャラクター・モード・初期ビルドのどれにするか、カード・手札を使うかは未決です。
- 同時に効く規則は、適用範囲、順序、同じ石を対象にしたときの扱いを定義します。生成や変換を含む連鎖には、各波で何が減るか、発火回数の上限は何かなど、処理が必ず終わる根拠が必要です。実時間やハッシュ表や ECS の列挙順に結果を委ねません。
- 盤面操作に加えて、導入したラン・報酬の選択もヘッドレス側で受理し、版と履歴から再現できるようにします。Godot・CLI・ボットが同じ合法操作と公開情報を使うことを確認します。将来の機能は開発方針に、配布版で実際にできる操作は[遊び方](docs/PLAY.md)に書きます。

設計の背景は[既存作品の調査](https://github.com/kjun1/echo-well/discussions/14)、[概念モデル](https://github.com/kjun1/echo-well/discussions/15)、[移行と評価](https://github.com/kjun1/echo-well/discussions/16)にあります。新しい実験の条件と結果は対応する Discussion と Issue に残します。

## 現行ルールを変更する場所

- [model.rs](src/model.rs) が盤面の形、石・操作・観測値、着地・消去・列詰めを定義します。ここから ECS、通信、Godot に依存させません。
- [runtime.rs](src/runtime.rs) が1局の Bevy World を所有します。入力・重力 → 固定・消去・生成の順を維持し、時間は受理した操作の tick、乱数はシード付き生成器から得ます。描画フレームと壁時計で局面を変えません。
- [protocol.rs](src/protocol.rs) がセッションと受理操作の履歴を管理します。[main.rs](src/main.rs) が CLI と WebSocket を同じ処理につなぎます。ECS の Entity は局外に公開しません。契約を変更したら[通信仕様](docs/protocol.md)と利用側も更新します。
- [自動プレイヤー](src/bots.rs) は公開盤面のコピーで候補を比較し、本局には人間と同じ操作だけを送ります。[Godot](frontend/) は操作・描画・音・一時的な演出を担当し、衝突や得点を独自に確定しません。
- 古い履歴の結果を変えるルール変更では、規則の版と旧版の再生方法を先に決めます。[基準履歴](scenarios/cascade-replay.json)や期待値の書き換えだけで互換性テストを通さないでください。

## ローカルで実行・検証する

Rust / Cargo 1.100.0、Godot 4.5.1 を CI と合わせます。Rust の依存は Cargo.lock を使います。

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
target/release/echo-well scenario scenarios/cascade.json
./play.sh --headless --script res://smoke.gd
./play.sh --headless --script res://ui_smoke.gd
./play.sh
```

Rust は rustfmt と Clippy に合わせ、規則の実装を再利用してください。Python の関数・モジュールには日本語の Google スタイルの docstring を付け、引数・戻り値・例外の意味を必要に応じて説明します。コード内の説明は原則日本語、外部公開済みの識別子は維持します。

不具合は seed、記号数、ルール版、操作列、期待した状態と実際の状態を記録します。修正に対応するシナリオやテストを通常の操作入口から実行してください。画面変更は入力試験だけでなく実際の表示も確認します。

バランスを変える前に仮説を記録し、同じシードと打ち切り条件で方策を比較します。リリースビルド後に `python3 scripts/evaluate.py` で[基準集計](tests/data/evaluation.json)を再現できます。得点だけでなく、生存・連鎖・戦略差を読み、変更の採否と根拠を Discussions に残してください。既知の留保群で調整した場合は別シードで検証します。

## GitHub での作業

1. [Discussions](https://github.com/kjun1/echo-well/discussions) に課題や案、選択肢、採用理由、実験の条件と解釈を残します。形式仕様、テスト用データ、配布物に同梱する遊び方はコードと一緒に管理します。
2. 具体的な作業になったら [Issue](https://github.com/kjun1/echo-well/issues) に目的・範囲・完了条件を書きます。元の Discussion と相互にリンクし、依存や再現条件があれば記載します。[Project](https://github.com/users/kjun1/projects/2) に加え、作業状態・優先度は Project、到達点は Milestone で管理します。
3. 変更の目的ごとにブランチを作り、コミットの件名は Conventional Commits で書きます。PR には関連 Issue、判断の理由、実行した検証、未検証の環境を書きます。完了条件を満たす PR は `Closes #番号` で結び、成功した CI を確認して統合します。
4. 検証結果・配布物へのリンクは該当 Issue に残し、完了時は Project の状態を Done にします。検証から新しい判断が生まれた場合は Discussion に戻します。

## リリース

Cargo.toml のパッケージ版と Cargo.lock を合わせ、プレリリースでは `1.0.0-alpha.1` のように識別子を付けます。Linux x86_64 のローカル配布試験は `./scripts/package-linux.sh` で行えます。Godot は公式 ZIP の SHA-512 と照合し、成果物と SHA-256 を dist に生成します。ビルド済みファイルは Git に登録しません。

1. リリース Issue で対応環境、主な変更、未完成・未検証の点をまとめます。main の CI とリリース対象のコミットを確認します。
2. パッケージ版に `v` を付けた新規タグをそのコミットに作成し、そのタグだけを push します。[配布ワークフロー](.github/workflows/release.yml) はテスト、評価の再現、展開したゲームの起動を確認したアーカイブとチェックサムを [Releases](https://github.com/kjun1/echo-well/releases) に掲載します。プレリリース版は正式版と分けて表示します。
3. 公開ノートに版固有の変更と制約を記載し、Releases から実際に再取得してチェックサム、連鎖シナリオ、Godot の接続・入力を確認します。リリース Issue と Milestone に結果を反映します。既存の配布物に修正が必要なら新しい版を切ります。
