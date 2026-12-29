ir68_base_y_offset:
 subx.w d7,d7
 add.w d0,d0
 addi.w #53660,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_car_stage_offset:
 subx.w d7,d7
 add.w d0,d0
 addi.w #54428,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_cursor_fix:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d1,d0
 addi.w #28914,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_gear_limit:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d0,d0
 add.w d0,d0
 add.w d1,d0
 add.w d0,d0
 add.w d1,d0
 add.w d0,d0
 addi.w #40,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_grade_delta:
 subx.w d7,d7
 add.w d0,d0
 neg.w d0
 add.w d7,d7
 tst.w d0
 rts

ir68_horizon_column:
 subx.w d7,d7
 lsl.w #8,d0
 add.w d0,d0
 add.w d0,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_label_fix:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d1,d0
 addi.w #28978,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_lane_center:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d0,d0
 add.w d0,d0
 add.w d1,d0
 lsl.w #3,d0
 addi.w #65464,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_next_column:
 subx.w d7,d7
 addi.w #32,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_pattern_offset:
 subx.w d7,d7
 lsl.w #3,d0
 addi.w #47516,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_pit_offset:
 subx.w d7,d7
 lsl.w #3,d0
 addi.w #47520,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_pitch_origin:
 subx.w d7,d7
 neg.w d0
 addi.w #16,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_points:
 subx.w d7,d7
 add.w d0,d0
 neg.w d0
 addi.w #42,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_scene_offset:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d1,d0
 add.w d0,d0
 add.w d0,d0
 addi.w #164,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_sign_offset:
 subx.w d7,d7
 add.w d0,d0
 addi.w #54172,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_view_height:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d1,d0
 add.w d0,d0
 add.w d1,d0
 lsl.w #4,d0
 neg.w d0
 addi.w #224,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_view_top:
 subx.w d7,d7
 move.w d0,d1
 add.w d0,d0
 add.w d1,d0
 add.w d0,d0
 add.w d1,d0
 lsl.w #4,d0
 add.w d7,d7
 tst.w d0
 rts

ir68_width_offset:
 subx.w d7,d7
 add.w d0,d0
 addi.w #53916,d0
 add.w d7,d7
 tst.w d0
 rts
