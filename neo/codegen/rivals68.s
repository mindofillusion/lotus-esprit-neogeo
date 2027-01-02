| Specialization of rival(i). d0 = index. a0 = Motion, a1 = Driver.
| Preserve all nonvolatile registers. Reuse the two pointers for i+1.
movem.l %d2-%d3/%a2,-(%sp)
move.w %d0,%d1
lsl.w #4,%d1
lea LOTUS+16,%a1
adda.w %d1,%a1
tst.w 14(%a1)
bne .Lrv_done
sub.w %d0,%d1
sub.w %d0,%d1
lea @FLEET,%a0
adda.w %d1,%a0
move.l (%a0),%d1
subi.l #344064,%d1
bpl.s .Lrv_wrap
add.l @LAP_RAW,%d1
.Lrv_wrap:
cmp.l @LAP_RAW,%d1
blt.s .Lrv_bounds
sub.l @LAP_RAW,%d1
.Lrv_bounds:
swap %d1
add.w %d1,%d1
move.w LOTUS+2,%d2
lsl.w #8,%d2
add.w %d2,%d2
add.w %d2,%d1
lea @BOUNDS,%a2
adda.w %d1,%a2
move.w 12(%a0),%d2
move.b 1(%a2),%d1
ext.w %d1
lsl.w #4,%d1
cmp.w %d1,%d2
blt.s .Lrv_left
tst.w 10(%a0)
ble.s .Lrv_in
neg.w 10(%a0)
.Lrv_in:
subq.w #4,%d2
bra.s .Lrv_speed
.Lrv_left:
move.b (%a2),%d1
ext.w %d1
lsl.w #4,%d1
cmp.w %d1,%d2
bge.s .Lrv_middle
tst.w 10(%a0)
bpl.s .Lrv_out
neg.w 10(%a0)
.Lrv_out:
addq.w #4,%d2
bra.s .Lrv_speed
.Lrv_middle:
add.w 10(%a0),%d2
.Lrv_speed:
move.w %d2,12(%a0)
moveq #0,%d1
move.w 4(%a0),%d1
move.w 8(%a0),%d3
sub.w %d1,%d3
bls.s .Lrv_target
lsr.w #7,%d3
addq.w #1,%d3
add.w %d3,%d1
bra.s .Lrv_queue
.Lrv_target:
move.w 8(%a0),%d1
.Lrv_queue:
move.w %d1,4(%a0)
cmpi.w #19,%d0
bge.s .Lrv_travel
move.l 14(%a0),%d3
sub.l (%a0),%d3
subi.l #16384,%d3
cmp.l %d1,%d3
bge.s .Lrv_travel
tst.w 30(%a1)
bne.s .Lrv_travel
move.w 18(%a0),4(%a0)
move.w %d1,18(%a0)
mulu.w #2575,%d1
swap %d1
move.w %d1,20(%a1)
move.l 8(%a0),%d1
move.l 22(%a0),8(%a0)
move.l %d1,22(%a0)
move.w %d1,22(%a1)
move.l %d3,%d1
bpl.s .Lrv_travel
moveq #0,%d1
.Lrv_travel:
add.l %d1,(%a0)
add.w 6(%a0),%d1
move.w (%a1),%d0
move.w @PERIOD,%d3
| Accumulate the quotient with no division, one subtract per step.
.Lrv_period:
sub.w %d3,%d1
bmi.s .Lrv_carry
addq.w #1,%d0
bra.s .Lrv_period
.Lrv_carry:
add.w %d3,%d1
move.w %d1,6(%a0)
move.w %d0,(%a1)
cmpi.w #16384,%d0
bcs.s .Lrv_pose
addq.w #1,LOTUS+12
move.w LOTUS+12,14(%a1)
.Lrv_pose:
move.w 4(%a0),%d1
mulu.w #2575,%d1
swap %d1
move.w %d1,4(%a1)
move.w 10(%a0),6(%a1)
| Signed table for the common lane range. Keep the general path for
| offsets beyond the verge, even if a future track allows wider lanes.
move.w %d2,%d1
addi.w #256,%d1
cmpi.w #512,%d1
bcc.s .Lrv_wide
lea .Lrv_transverse(%pc),%a2
move.b 0(%a2,%d1.w),%d1
ext.w %d1
bra.s .Lrv_limit
.Lrv_wide:
move.w %d2,%d1
bpl.s .Lrv_magnitude
neg.w %d1
.Lrv_magnitude:
subi.w #208,%d1
lsr.w #3,%d1
addi.w #108,%d1
.Lrv_sign:
tst.w %d2
bpl.s .Lrv_limit
neg.w %d1
.Lrv_limit:
sub.w 2(%a1),%d1
cmpi.w #8,%d1
ble.s .Lrv_min
moveq #8,%d1
.Lrv_min:
cmpi.w #-8,%d1
bge.s .Lrv_x
moveq #-8,%d1
.Lrv_x:
add.w %d1,2(%a1)
.Lrv_done:
movem.l (%sp)+,%d2-%d3/%a2
rts
.Lrv_transverse:
@TRANSVERSE
