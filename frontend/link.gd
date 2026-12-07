extends Node
## A single outstanding JSON request keeps input, rewards and responses in order.

signal observed(response: Dictionary)
signal disconnected(reason: String)

var socket := WebSocketPeer.new()
var pending := false
var active := false
var opened := false
var timeout := 0.0
var endpoint := ""

func connect_local() -> void:
	if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
		socket.close()
	socket = WebSocketPeer.new()
	opened = false
	pending = false
	active = true
	timeout = 5.0
	var url := endpoint if not endpoint.is_empty() else OS.get_environment("PLEATWAKE_URL")
	if socket.connect_to_url(url if not url.is_empty() else "ws://127.0.0.1:8765") != OK:
		_fail("Invalid local server address.")

func request(command: Dictionary) -> bool:
	if not active or pending or socket.get_ready_state() != WebSocketPeer.STATE_OPEN:
		return false
	if socket.send_text(JSON.stringify(command)) != OK:
		_fail("Could not send the command.")
		return false
	pending = true
	timeout = 5.0
	return true

func _process(delta: float) -> void:
	if not active:
		return
	socket.poll()
	match socket.get_ready_state():
		WebSocketPeer.STATE_OPEN:
			if not opened:
				opened = true
				request({"op":"snapshot"})
			while active and socket.get_available_packet_count() > 0:
				var message: Variant = JSON.parse_string(socket.get_packet().get_string_from_utf8())
				if not message is Dictionary or not message.has("ok"):
					_fail("Unexpected reply from the local server.")
					return
				pending = false
				observed.emit(message)
		WebSocketPeer.STATE_CLOSED:
			_fail("The local server is offline.")
	if pending or not opened:
		timeout -= delta
		if timeout <= 0:
			_fail("The local server stopped responding.")

func _fail(reason: String) -> void:
	active = false
	pending = false
	if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
		socket.close()
	disconnected.emit(reason)

func _exit_tree() -> void:
	if socket.get_ready_state() == WebSocketPeer.STATE_OPEN:
		socket.close()
