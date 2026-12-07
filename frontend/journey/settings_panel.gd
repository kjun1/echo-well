extends CenterContainer

signal back_requested
signal updated(section: String)
const Preferences = preload("res://journey/preferences.gd")
var prefs: Preferences
var capturing := ""
var key_buttons := {}

func _ready() -> void:
	for slider in [%Master,%Music,%Effects]: slider.value_changed.connect(_levels)
	%Mute.toggled.connect(_levels)
	%WindowMode.toggled.connect(_window_mode)
	for extent in Preferences.SIZES: %Size.add_item("%d × %d" % [extent.x, extent.y])
	%Size.item_selected.connect(_size_selected)
	for action in Preferences.BINDINGS:
		var label := Label.new()
		label.text = tr(Preferences.BINDINGS[action])
		%Keys.add_child(label)
		var button := Button.new()
		button.custom_minimum_size.x = 165
		button.pressed.connect(_capture.bind(action))
		%Keys.add_child(button)
		key_buttons[action] = button
	%Reset.pressed.connect(_reset)
	%Back.pressed.connect(back_requested.emit)

func setup(settings: Preferences) -> void:
	prefs = settings
	capturing = ""
	%KeyStatus.text = ""
	%WindowMode.set_pressed_no_signal(prefs.fullscreen)
	%Size.select(prefs.resolution)
	%Size.disabled = prefs.fullscreen
	%Mute.set_pressed_no_signal(prefs.muted)
	%Master.set_value_no_signal(prefs.master)
	%Music.set_value_no_signal(prefs.music)
	%Effects.set_value_no_signal(prefs.effects)
	_labels()
	%Back.grab_focus.call_deferred()

func _readout(value: float) -> String:
	return tr("Off") if value <= -40.0 else tr("%d dB") % int(value)

func _labels() -> void:
	%MasterValue.text = _readout(%Master.value)
	%MusicValue.text = _readout(%Music.value)
	%EffectsValue.text = _readout(%Effects.value)
	for action in key_buttons: key_buttons[action].text = Preferences.key_label(action)

func _levels(_value: Variant) -> void:
	prefs.master = %Master.value
	prefs.music = %Music.value
	prefs.effects = %Effects.value
	prefs.muted = %Mute.button_pressed
	_labels()
	updated.emit("audio")

func _window_mode(on: bool) -> void:
	prefs.fullscreen = on
	%Size.disabled = on
	updated.emit("window")

func _size_selected(index: int) -> void:
	prefs.resolution = index
	updated.emit("window")

func _capture(action: String) -> void:
	capturing = action
	%KeyStatus.text = tr("Press a new key for %s. Esc cancels.") % tr(Preferences.BINDINGS[action])

func capture_input(e: InputEvent) -> bool:
	if capturing == "": return false
	if e.is_action_pressed("ui_cancel"):
		capturing = ""
		%KeyStatus.text = ""
	elif e is InputEventKey and e.pressed and not e.echo:
		%KeyStatus.text = prefs.rebind(capturing,e)
		if %KeyStatus.text.is_empty():
			capturing = ""
			_labels()
			updated.emit("keys")
	return true

func _reset() -> void:
	prefs.reset_keys()
	capturing = ""
	%KeyStatus.text = ""
	_labels()
	updated.emit("keys")
