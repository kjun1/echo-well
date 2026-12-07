extends Node2D
## Each relic has a different silhouette and path. The server has already charged or spent it.

const ART = preload("res://ui/relic_art.gd")
var motion: Tween

func clear() -> void:
	if motion: motion.kill()
	hide()

func play(style: String, filling: bool, hand: Vector2, foe: Vector2) -> void:
	clear()
	show()
	var edge := style=="edge"
	$Emblem.texture=ART.emblem(style)
	$Needles.visible=edge
	$Thread.visible=style=="dew"
	modulate.a=1
	rotation=0.0
	scale=Vector2.ONE*(.66 if filling else .84)
	motion=create_tween()
	if filling:
		# Needles stack upward; the winding thread drops and settles into the palm.
		position=hand+Vector2(-18,36) if edge else hand+Vector2(-28,-40)
		motion.tween_property(self,"position",hand,.20).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
		motion.parallel().tween_property(self,"rotation",-.16 if edge else .55,.22)
		motion.tween_interval(.12)
	else:
		var control:=hand.lerp(foe,.53)+Vector2(0, -8 if edge else -69)
		motion.tween_method(func(t:float): position=hand.bezier_interpolate(control,control,foe,t),0.0,1.0,.18 if edge else .28)
		motion.parallel().tween_property(self,"rotation",.15 if edge else .90,.22)
		motion.tween_property(self,"scale",Vector2.ONE*1.1,.11)
	motion.tween_property(self,"modulate:a",0.0,.16)
	motion.tween_callback(hide)
