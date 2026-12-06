extends Node

signal reply(message: Dictionary)
signal failed(reason: String)

var peer := WebSocketPeer.new()
var pending := false
var connected_once := false
var stopped := true
var remaining := 0.0

func start() -> void:
	var address := OS.get_environment("ECHO_URL")
	if address.is_empty():
		address = "ws://127.0.0.1:8765"
	if peer.get_ready_state() == WebSocketPeer.STATE_OPEN:
		peer.close()
	peer = WebSocketPeer.new()
	connected_once = false
	pending = false
	stopped = false
	remaining = 5.0
	if peer.connect_to_url(address) != OK:
		_fail("Invalid server address.")

func request(data: Dictionary) -> bool:
	if stopped or pending or peer.get_ready_state() != WebSocketPeer.STATE_OPEN:
		return false
	if peer.send_text(JSON.stringify(data)) != OK:
		_fail("Could not send the request.")
		return false
	pending = true
	remaining = 5.0
	return true

func _process(delta: float) -> void:
	if stopped:
		return
	peer.poll()
	match peer.get_ready_state():
		WebSocketPeer.STATE_OPEN:
			if not connected_once:
				connected_once = true
				request({"op": "new"})
			while not stopped and peer.get_available_packet_count() > 0:
				var value: Variant = JSON.parse_string(peer.get_packet().get_string_from_utf8())
				if not value is Dictionary or not value.has("ok"):
					_fail("Unexpected response from the server.")
					return
				pending = false
				reply.emit(value)
		WebSocketPeer.STATE_CLOSED:
			_fail("The local server is unavailable.")
	if not connected_once or pending:
		remaining -= delta
		if remaining <= 0.0:
			_fail("The server did not respond.")

func _fail(reason: String) -> void:
	stopped = true
	pending = false
	if peer.get_ready_state() == WebSocketPeer.STATE_OPEN:
		peer.close()
	failed.emit(reason)

func _exit_tree() -> void:
	if peer.get_ready_state() == WebSocketPeer.STATE_OPEN:
		peer.close()
