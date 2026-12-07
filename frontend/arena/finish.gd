extends Node
## A local hit-stop and the authored actor clips present an already settled win.

signal cue(key: String)
signal reveal
signal caption(text: String)

const HIT_HOLD := 0.085
const JINGLE_ONSET := 0.20
var running := false
var sequence: Tween
var recoil: Tween

func cancel() -> void:
	if sequence: sequence.kill()
	if recoil: recoil.kill()
	running=false
	%EnemyMotion.position=Vector2.ZERO
	%EnemyMotion.modulate.a=1
	%FinishStamp.hide()

func start(final_hit:Dictionary, foe_name:String, is_technique:bool) -> void:
	cancel()
	running=true
	var source:=str(final_hit.get("source","cut"))
	var pose:="parry" if source=="dew_spindle" else ("technique" if is_technique or source=="seam_ripper" else "attack")
	_impact_frame(%Hero,pose)
	_impact_frame(%Enemy,"hit")
	%EnemyMotion.position=Vector2(6,-2)
	%Slash.position=%EnemyMark.position+Vector2(0,-136)
	%Slash.default_color=Color("#fd886c")
	%Slash.show()
	%Popup.text="−%d" % int(final_hit.get("amount",0))
	%Popup.position=%EnemyMark.position+Vector2(35,-165)
	%Popup.modulate.a=1.0
	%Popup.visible=not final_hit.is_empty()
	%FinishText.text=tr("FOE_DEFEATED") % foe_name
	%FinishStamp.show()
	caption.emit(tr("FINAL_HIT") % str(final_hit.get("source","cut")).capitalize())
	cue.emit("defeat")

	var clip_time:=_knockout_length()
	sequence=create_tween()
	sequence.tween_interval(HIT_HOLD)
	sequence.tween_callback(_release)
	sequence.tween_interval(JINGLE_ONSET-HIT_HOLD)
	sequence.tween_callback(_celebrate)
	# The fanfare can ring out over the choices; no audio callback advances the game.
	var reveal_at:=clampf(HIT_HOLD+clip_time+.10,.84,1.32)
	sequence.tween_interval(reveal_at-JINGLE_ONSET-.12)
	sequence.tween_property(%EnemyMotion,"modulate:a",0.0,.12)
	sequence.tween_callback(_complete)

func _impact_frame(actor:AnimatedSprite2D, tag:String) -> void:
	actor.act(tag,true)
	var count:=actor.sprite_frames.get_frame_count(tag)
	if count>0: actor.set_frame_and_progress(mini(2,count-1),0.0)
	actor.pause()

func _knockout_length() -> float:
	var frames:SpriteFrames=%Enemy.sprite_frames
	if not frames.has_animation("knockout"): return .75
	var length:=0.0
	for i in frames.get_frame_count("knockout"):
		length+=frames.get_frame_duration("knockout",i)
	return length/frames.get_animation_speed("knockout")

func _release() -> void:
	%Hero.play()
	%Enemy.act("knockout",true)
	# Give the impact a little travel; the different exits themselves are drawn, not scaled stills.
	recoil=create_tween()
	recoil.tween_property(%EnemyMotion,"position",Vector2(15,-5),.11).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
	recoil.tween_property(%EnemyMotion,"position",Vector2(7,2),.24).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	%Slash.hide()

func _celebrate() -> void:
	%Popup.hide()
	%Hero.act("win",true)
	cue.emit("victory")

func _complete() -> void:
	running=false
	%FinishStamp.hide()
	reveal.emit()
