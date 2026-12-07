extends CenterContainer
## Edits a draft of the user's mixer preferences; the application owns persistence.
signal back_requested
signal levels_changed(muted: bool, music_db: float, effects_db: float)

func _ready() -> void:
	%Mute.toggled.connect(func(_on: bool): _changed())
	%Music.value_changed.connect(func(_value: float): _changed())
	%Effects.value_changed.connect(func(_value: float): _changed())
	%Back.pressed.connect(back_requested.emit)
	_labels()

func setup(muted: bool, music_db: float, effects_db: float) -> void:
	%Mute.set_pressed_no_signal(muted)
	%Music.set_value_no_signal(music_db)
	%Effects.set_value_no_signal(effects_db)
	_labels()

func _readout(value: float) -> String:
	return tr("Off") if value <= -40.0 else tr("%d dB") % int(value)

func _labels() -> void:
	%MusicValue.text = _readout(%Music.value)
	%EffectsValue.text = _readout(%Effects.value)

func _changed() -> void:
	_labels()
	levels_changed.emit(%Mute.button_pressed, %Music.value, %Effects.value)
