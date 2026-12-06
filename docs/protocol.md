# CLI と通信

`cargo build --release --locked` の後、以下はプロジェクトのルートで実行できます。Linux 配布版では `target/release/echo-well` を `bin/echo-well` に読み替えてください。

```sh
target/release/echo-well stdio <<'JSONL'
{"op":"new","seed":8,"colors":3}
{"op":"legal"}
{"op":"step","action":"left"}
{"op":"step","action":"hard_drop"}
{"op":"text"}
{"op":"advance","to":24}
{"op":"save"}
{"op":"end"}
JSONL
```

標準入出力では1行1要求・1行1応答です。WebSocket は `echo-well serve 8765` で起動し、表示されたローカルURLに接続します。1つのテキストメッセージに同じ JSON 要求を1つ入れます。ポート0は空きポートの自動選択です。ゲームは接続単位に独立しており、切断するとその局を破棄します。

| op | 引数と応答 |
|---|---|
| new | seed は符号なし64ビット整数、省略時は新規抽選。colors は2〜4（既定3）。空の局に置き換える |
| snapshot / legal | 状態と合法手。時刻を進めない |
| step | action は left / right / flip / soft_drop / hard_drop / wait。1 tick の結果と事象を返す |
| advance | to は**絶対** tick。最大10,000 tickずつ wait する。終了時はその tick で止まり、途中の事象も順番に返す |
| events | 直近の更新の事象。読んでも消費しない。新規開始・復元の直後は空 |
| text | text に盤面を返す。「.」は空、英大文字は固定石、小文字は落下組 |
| save | journal に版・初期条件・操作履歴を返す |
| load | journal を渡す。全操作がこの版で再現できた場合にだけ局を置き換える |
| end | ended:true を返してセッションを閉じる |

更新・観測の正常応答には ok:true, version, seed, snapshot, legal, events が入ります。text / save / end は表の専用応答です。エラーは ok:false と error で、違法な操作は tick にも履歴にも加わりません。Snapshot の board は上から下への行配列、0は空。active の x,y は上の石、stones は上・下の順です。landing_y はその位置で即時落下したときの上の石の行です。over が true なら active と landing_y は null です。interval と gravity_in はそれぞれ自然落下間隔と残り tick です。

固定時の Event は locked → clear（0波以上）→ spawned または game_over。clear.cells はその波の消去前の [x,y] で、重複せず、points はその波だけの加点です。

## 保存・復元とシナリオ

```sh
cli=target/release/echo-well
printf '%s\n' '{"op":"new","seed":8}' '{"op":"step","action":"left"}' '{"op":"save"}' \
  | "$cli" stdio | tail -1 | jq '.journal' > saved.json
"$cli" replay saved.json
jq -c '{op:"load",journal:.}' saved.json | "$cli" stdio
"$cli" scenario scenarios/cascade.json
"$cli" batch search 10000 32 160 3
```

replay は最終状態を出力して終了します。続けて操作するには常駐する stdio または WebSocket で load を使います。JavaScript などで大きな seed を渡す場合は整数精度に注意してください。自動生成の seed は52ビット以内です。

[連鎖シナリオ](../scenarios/cascade.json)は通常の操作だけで縦と横の2連鎖・90点を作ります。シナリオの各 step は request と、応答に期待する値を JSON Pointer で指定する expect で構成します。不一致は終了コード1です。[同じ局面の履歴](../scenarios/cascade-replay.json)は第1版の互換性確認にも使います。

batch の引数は「戦略、先頭シード、局数、1局あたりの組数上限、記号数」。random / heuristic / search が使えます。出力の runs は局別、summary は集計です。上限到達はゲームオーバーではありません。
