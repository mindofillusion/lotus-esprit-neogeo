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
