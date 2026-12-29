ir68_pit_offset:
 subx.w d7,d7
 lsl.w #3,d0
 addi.w #47520,d0
 add.w d7,d7
 tst.w d0
 rts
