extends Control
## Run this scene (F6) with a selection from the inspector, or pass it after -- on the CLI.

@export var selection := "character neri"
const GAME = preload("res://main.tscn")
var category:=""
var subject:=""
var expected_deck:=""
var tag:="idle"
var running:=true
var game: Control
var checked_snapshot:=false

func _ready() -> void:
	var args:=OS.get_cmdline_user_args()
	if args.is_empty():
		args=selection.split(" ",false)
	%Pause.pressed.connect(_toggle)
	%Animations.item_selected.connect(_select_tag)
	%Performer.animation_finished.connect(_repeat)
	if args.size()<2:
		_error("Choose character ID, animation ID TAG, ui reward, music battle, or encounter ID [DECK].")
		return
	category=args[0]
	subject=args[1]
	if category in ["character","animation"]:
		if category=="animation" and args.size()!=3:
			_error("Usage: animation ACTOR TAG")
			return
		_character(str(args[2]) if category=="animation" else "idle")
	elif category=="music" and preload("res://audio/playlist.tres").slots.has(subject):
		%Score.stream=preload("res://audio/playlist.tres").slots[subject]
		%Title.text=subject.capitalize()+" score"
		%Subtitle.text="LMMS arrangement   /   Music bus"
		%Listen.show()
		if %Score.stream: %Score.play()
		else: %Subtitle.text="No music assigned"
	elif category=="encounter" or category=="ui" and subject=="reward":
		expected_deck=str(args[2]) if args.size()>2 else "migration"
		_encounter()
	else:
		_error("Unknown preview: "+" ".join(args))

func _character(requested: String) -> void:
	var id:=subject
	if not %Performer.LIBRARY.rigs.has(id):
		# Source atlas filenames are also accepted; canonical rig IDs come from the generated library.
		for key in %Performer.LIBRARY.rigs:
			var frames:SpriteFrames=%Performer.LIBRARY.rigs[key]
			var tile:=frames.get_frame_texture("idle",0) as AtlasTexture
			if tile.atlas.resource_path.get_file().get_basename()==subject:
				id=key
				break
	if not %Performer.equip(id):
		_error("Unknown actor: "+subject)
		return
	if not %Performer.sprite_frames.has_animation(requested):
		_error("No animation called %s on %s." % [requested,subject])
		return
	%Title.text=subject.capitalize()
	%Subtitle.text="Tagged sprite animation"
	%Stage.show()
	%Animations.show()
	for a in %Performer.sprite_frames.get_animation_names():
		%Animations.add_item(a)
		if a==requested: %Animations.select(%Animations.item_count-1)
	tag=requested
	%Performer.act(tag,true)

func _select_tag(idx:int) -> void:
	tag=%Animations.get_item_text(idx)
	running=true
	%Pause.text="Pause"
	%Performer.act(tag,true)

func _repeat() -> void:
	if running and category in ["animation","character"]:
		%Performer.act(tag,true)

func _toggle() -> void:
	running=not running
	%Pause.text="Pause" if running else "Play"
	if category=="music":
		%Score.stream_paused=not running
	elif running: %Performer.play()
	else: %Performer.pause()

func _encounter() -> void:
	var address:=OS.get_environment("PLEATWAKE_PREVIEW_URL")
	if address.is_empty(): address=OS.get_environment("PLEATWAKE_URL")
	if address.is_empty():
		_error("Start this live preview with: just preview "+("ui reward" if category=="ui" else "encounter %s %s" % [subject,expected_deck]))
		return
	%Layout.hide()
	game=GAME.instantiate()
	game.preview_mode=true
	game.get_node("LocalRuntime").endpoint=address
	add_child(game)
	game.link.observed.connect(_check_encounter)

func _check_encounter(data:Dictionary) -> void:
	if checked_snapshot or not data.get("ok",false) or not data.has("snapshot"): return
	checked_snapshot=true
	var s:Dictionary=data.snapshot
	if category=="ui" and s.phase!="reward" or category=="encounter" and (subject not in [s.stage_id,s.enemy_id] or expected_deck!=s.deck_id):
		game.queue_free()
		%Layout.show()
		_error("The server is running a different fixture. Restart it using just preview "+("ui reward" if category=="ui" else "encounter %s %s" % [subject,expected_deck]))
		return
	if category=="encounter":
		game.panel.paused=false
	print("Preview ready: %s %s / %s · %s" % [category,subject,s.stage_id,s.deck_id])

func _process(_delta:float) -> void:
	if not is_node_ready() or category!="music" or not %Score.stream: return
	var t:float=%Score.get_playback_position()
	var length:float=%Score.stream.get_length()
	%Playhead.max_value=length
	%Playhead.value=t
	%Time.text="%02d:%02d / %02d:%02d" % [int(t)/60,int(t)%60,int(length)/60,int(length)%60]

func _error(reason:String) -> void:
	%Title.text="Preview unavailable"
	%Subtitle.text=reason
	%Pause.hide()
	printerr(reason)
	# A bad command in CI must fail; in the editor leave the actionable message on screen.
	if not OS.get_cmdline_user_args().is_empty():
		get_tree().quit(1)
