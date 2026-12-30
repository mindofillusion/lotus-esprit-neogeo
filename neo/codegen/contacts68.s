| Backend IR68. ORDER contains twenty u16 indices, with a sixteen-byte
| record per car. All order cursors here are BYTE offsets, including wrap.
movem.l %d2-%d7/%a2-%a6,-(%sp)
lea @ORDER,%a0
lea LOTUS+16,%a1
lea @WIDTHS+3888,%a4
moveq #2,%d6
.Lrc_sort:
move.w (%a0,%d6.w),%d0
move.w %d0,%d1
lsl.w #4,%d1
move.w (%a1,%d1.w),%d1
andi.w #8191,%d1
move.w %d6,%d2
.Lrc_compare:
move.w -2(%a0,%d2.w),%d3
move.w %d3,%d4
lsl.w #4,%d4
move.w (%a1,%d4.w),%d4
andi.w #8191,%d4
cmp.w %d1,%d4
bhs.s .Lrc_insert
move.w %d3,(%a0,%d2.w)
subq.w #2,%d2
bne.s .Lrc_compare
.Lrc_insert:
move.w %d0,(%a0,%d2.w)
addq.w #2,%d6
cmpi.w #40,%d6
bne.s .Lrc_sort
| Split the cyclic order at the first free interval.
moveq #0,%d5
move.w (%a0),%d0
lsl.w #4,%d0
move.w (%a1,%d0.w),%d1
move.w 38(%a0),%d0
lsl.w #4,%d0
move.w (%a1,%d0.w),%d2
sub.w %d1,%d2
andi.w #8191,%d2
cmpi.w #128,%d2
bhs.s .Lrc_first
.Lrc_cut:
addq.w #2,%d5
move.w (%a0,%d5.w),%d0
lsl.w #4,%d0
move.w (%a1,%d0.w),%d2
sub.w %d2,%d1
andi.w #8191,%d1
cmpi.w #128,%d1
bhs.s .Lrc_first
move.w %d2,%d1
cmpi.w #38,%d5
bne.s .Lrc_cut
moveq #0,%d5
.Lrc_first:
movea.w %d5,%a5
movea.w %d5,%a6
moveq #0,%d7
bra .Lrc_next
.Lrc_visit:
move.w %a6,%d5
move.w (%a0,%d5.w),%d1
move.w %d1,%d0
lsl.w #4,%d0
lea (%a1,%d0.w),%a2
tst.w 14(%a2)
bne .Lrc_next
subq.w #2,%d5
bpl.s .Lrc_head
moveq #38,%d5
.Lrc_head:
move.w (%a0,%d5.w),%d0
lsl.w #4,%d0
move.w (%a1,%d0.w),%d2
sub.w (%a2),%d2
lsl.w #3,%d2
asr.w #3,%d2
cmpi.w #48,%d2
bge .Lrc_next
| Inline fit. Count is saved while d7 holds steer. Signed divisions
| by two round towards zero. d3 and d4 keep the lateral interval.
move.w %d7,-(%sp)
move.w 6(%a2),%d7
cmp.w -12(%a1),%d1
blo.s .Lrc_restart
tst.w %d7
bpl.s .Lrc_half
addq.w #1,%d7
.Lrc_half:
asr.w #1,%d7
.Lrc_restart:
move.w #-130,%d3
move.w #130,%d4
move.w %a6,%d5
move.w (%sp),%d6
.Lrc_pair:
subq.w #2,%d5
bpl.s .Lrc_node
moveq #38,%d5
.Lrc_node:
move.w (%a0,%d5.w),%d1
move.w %d1,%d0
lsl.w #4,%d0
lea (%a1,%d0.w),%a3
move.w (%a3),%d2
sub.w (%a2),%d2
lsl.w #3,%d2
asr.w #3,%d2
cmpi.w #48,%d2
bge .Lrc_limit
cmpi.w #-48,%d2
ble .Lrc_skip
tst.w 14(%a3)
bne .Lrc_skip
move.w 2(%a2),%d0
sub.w 2(%a3),%d0
addi.w #99,%d0
cmpi.w #198,%d0
bhi .Lrc_skip
cmp.w -12(%a1),%d1
bhs.s .Lrc_ai
move.w 6(%a3),%d1
bra.s .Lrc_angle
.Lrc_ai:
move.w 6(%a3),%d1
tst.w %d1
bpl.s .Lrc_half2
addq.w #1,%d1
.Lrc_half2:
asr.w #1,%d1
.Lrc_angle:
cmpi.w #99,%d0
blo.s .Lrc_left
move.w %d7,%d0
muls.w #864,%d0
muls.w #96,%d1
add.w %d1,%d0
add.w %d2,%d0
move.b (%a4,%d0.w),%d0
ext.w %d0
add.w 2(%a3),%d0
cmp.w %d3,%d0
ble.s .Lrc_skip
move.w %d0,%d3
sub.w 2(%a2),%d0
cmpi.w #14,%d0
bgt.s .Lrc_back
bra.s .Lrc_bound
.Lrc_left:
muls.w #864,%d1
move.w %d7,%d0
muls.w #96,%d0
add.w %d1,%d0
sub.w %d2,%d0
move.b (%a4,%d0.w),%d0
ext.w %d0
move.w 2(%a3),%d1
sub.w %d0,%d1
cmp.w %d4,%d1
bge.s .Lrc_skip
move.w %d1,%d4
sub.w 2(%a2),%d1
cmpi.w #-14,%d1
blt.s .Lrc_back
.Lrc_bound:
cmp.w %d4,%d3
bgt.s .Lrc_back
.Lrc_skip:
subq.w #1,%d6
bne .Lrc_pair
bra.s .Lrc_limit
.Lrc_back:
move.w 4(%a3),%d0
cmp.w 4(%a2),%d0
bge.s .Lrc_penalty
move.w %d0,4(%a2)
.Lrc_penalty:
move.w %a6,%d1
move.w (%a0,%d1.w),%d1
cmp.w -12(%a1),%d1
bhs.s .Lrc_depth
tst.w 10(%a2)
bne.s .Lrc_depth
move.w #24,10(%a2)
move.w 4(%a2),%d0
asr.w #3,%d0
sub.w %d0,4(%a2)
.Lrc_depth:
tst.w (%a2)
beq.s .Lrc_limit
moveq #48,%d0
sub.w %d2,%d0
sub.w %d0,(%a2)
bcc.s .Lrc_recheck
clr.w (%a2)
.Lrc_recheck:
cmp.w (%sp),%d6
bne .Lrc_restart
bra.s .Lrc_done
.Lrc_limit:
move.w 2(%a2),%d0
cmp.w %d3,%d0
bge.s .Lrc_upper
move.w %d3,%d0
.Lrc_upper:
cmp.w %d4,%d0
ble.s .Lrc_side
move.w %d4,%d0
.Lrc_side:
cmp.w 2(%a2),%d0
beq.s .Lrc_done
move.w %d0,2(%a2)
move.w %a6,%d1
move.w (%a0,%d1.w),%d1
cmp.w -12(%a1),%d1
bhs.s .Lrc_done
tst.w 10(%a2)
bne.s .Lrc_done
move.w #24,10(%a2)
move.w 4(%a2),%d0
asr.w #4,%d0
sub.w %d0,4(%a2)
.Lrc_done:
move.w (%sp)+,%d7
move.w %a6,%d5
move.w (%a0,%d5.w),%d3
.Lrc_shift:
cmp.w %a5,%d5
beq.s .Lrc_place
move.w %d5,%d1
subq.w #2,%d1
bpl.s .Lrc_before
moveq #38,%d1
.Lrc_before:
move.w (%a0,%d1.w),%d4
move.w %d4,%d0
lsl.w #4,%d0
move.w (%a2),%d2
sub.w (%a1,%d0.w),%d2
lsl.w #3,%d2
asr.w #3,%d2
ble.s .Lrc_place
move.w %d4,(%a0,%d5.w)
move.w %d1,%d5
bra.s .Lrc_shift
.Lrc_place:
move.w %d3,(%a0,%d5.w)
.Lrc_next:
addq.w #1,%d7
cmpi.w #20,%d7
beq.s .Lrc_exit
addq.w #2,%a6
cmpa.w #40,%a6
bne .Lrc_visit
suba.l %a6,%a6
bra .Lrc_visit
.Lrc_exit:
movem.l (%sp)+,%d2-%d7/%a2-%a6
rts
