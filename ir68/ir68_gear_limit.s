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
