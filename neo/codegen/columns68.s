| IR68 sprites68. Seven words of header/column state stay in registers.
| d0=x, d1=y, a0=size, a1=angle, stack slots=paint, limit.
movem.l %d2-%d5/%a2,-(%sp)
move.w %a1,%d2
cmpi.w #10,%d2
ble.s .Lsc_min
moveq #10,%d2
.Lsc_min:
cmpi.w #-10,%d2
bge.s .Lsc_size
moveq #-10,%d2
.Lsc_size:
move.w %a0,%d3
muls.w #21,%d3
add.w %d2,%d3
subi.w #116,%d3
cmpi.w #2,LOTUS+4
bne.s .Lsc_bank
addi.w #714,%d3
.Lsc_bank:
andi.l #65535,%d3
lsl.l #6,%d3
lea @COLUMNS,%a0
adda.l %d3,%a0
move.w (%a0)+,%d2
move.w @FIRST,%d5
move.w %d5,%d3
add.w %d2,%d3
cmp.w 30(%sp),%d3
bhi .Lsc_end
move.w %d3,@FIRST
subq.w #1,%d5
move.w @PAGE,%d3
add.w %d5,%d3
lea 0x3c0002,%a2
move.w %d3,%d4
addi.w #0x8400,%d4
move.w %d4,-2(%a2)
add.w (%a0)+,%d0
lsl.w #7,%d0
move.w %d2,%d4
subq.w #1,%d4
bmi.s .Lsc_end
.Lsc_x:
move.w %d0,(%a2)
addi.w #2048,%d0
dbra %d4,.Lsc_x
add.w %d5,%d5
lea @YLIST,%a1
adda.w %d5,%a1
lsl.w #6,%d3
move.w 26(%sp),%d0
addq.w #8,%d0
lsl.w #8,%d0
neg.w %d1
addi.w #504,%d1
lsl.w #7,%d1
subq.w #1,%d2
.Lsc_column:
move.w (%a0)+,%d4
move.w %d4,%d5
add.w %d1,%d5
move.w %d5,(%a1)+
move.w %d3,-2(%a2)
move.w (%a0)+,(%a2)
move.w %d0,(%a2)
andi.w #63,%d4
cmpi.w #1,%d4
bls.s .Lsc_one
move.w (%a0),(%a2)
move.w %d0,(%a2)
cmpi.w #2,%d4
beq.s .Lsc_one
move.w 2(%a0),(%a2)
move.w %d0,(%a2)
.Lsc_one:
addq.l #4,%a0
addi.w #64,%d3
dbra %d2,.Lsc_column
.Lsc_end:
movem.l (%sp)+,%d2-%d5/%a2
rts
