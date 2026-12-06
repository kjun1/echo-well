extends SceneTree
## Start a game, lock a pair and read back the result through the real Godot client.

const Link = preload("res://link.gd")
var link := Link.new()
var phase := 0
var last_board := []
var clock := 0.0

func _initialize() -> void:
	root.add_child(link)
	link.reply.connect(_on_reply)
	link.failed.connect(_fail)
	link.start()

func _process(delta: float) -> bool:
	clock += delta
	if clock > 12:
		_fail("timeout")
	return false

func _on_reply(message: Dictionary) -> void:
	if not message.get("ok", false) or not message.has("snapshot"):
		_fail(str(message))
		return
	var snap: Dictionary = message.snapshot
	match phase:
		0:
			if snap.tick != 0 or snap.board.size() != 12 or not "hard_drop" in message.legal:
				_fail("unexpected initial snapshot")
				return
			phase = 1
			link.request({"op":"step", "action":"hard_drop"})
		1:
			if snap.placed != 1 or snap.tick != 1 or message.events.is_empty():
				_fail("drop did not advance runtime")
				return
			phase = 2
			last_board = snap.board
			link.request({"op":"snapshot"})
		2:
			if snap.board != last_board or snap.placed != 1:
				_fail("snapshot query changed the game")
				return
			print("Godot WebSocket integration OK: new -> hard_drop -> snapshot")
			quit()

func _fail(detail: String) -> void:
	printerr(detail)
	quit(1)
