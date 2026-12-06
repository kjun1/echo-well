# 反響井戸の開発手順

- 盤面規則は [model.rs](src/model.rs)、時計・乱数・確定処理は [runtime.rs](src/runtime.rs) で変更します。Godot は状態を描き、操作を送ります。自動プレイヤーは観測した盤面のコピーで候補を比較し、実局には通常の操作だけを送ります。
- 新しい操作・観測項目は [通信仕様](docs/protocol.md)、CLI、Godot の利用箇所と合わせて確認します。公開済みの履歴で盤面や得点が変わる変更ではルールの版を分け、既存版をどう再生するかを決めます。
- `cargo test --locked` と `cargo clippy --locked --all-targets -- -D warnings` の後、`./play.sh --headless --script res://ui_smoke.gd` で実サーバーと本番シーンをつなぎます。表示変更は実際にウィンドウでも読みやすさを確認します。
- 連鎖は [基準シナリオ](scenarios/cascade.json) と [基準履歴](scenarios/cascade-replay.json) で再現できます。異常を見つけたらシード、記号数、操作列を残し、通常の入口から再現させます。
- バランス変更時は [評価記録](docs/evaluation.md) を起点に仮説を決め、同じシード・打切り条件で比較します。総得点だけでなく、生存・連鎖・戦略差を見て判断します。既知の留保群で調整した場合は別シードで確かめます。
- 配布は `./scripts/package-linux.sh`。フォントと同梱バイナリのライセンスは配布物に含めます。ローカル成果物は [dist/](dist/) に出力します。
