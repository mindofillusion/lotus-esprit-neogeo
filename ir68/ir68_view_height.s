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
