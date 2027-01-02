| Stable insertion sort of the render order. Index by 16-byte Driver.
movem.l %d2-%d5/%a2-%a3,-(%sp)
lea @ORDER,%a0
lea LOTUS+16,%a1
lea 2(%a0),%a2
moveq #18,%d0
.Lord_outer:
move.w (%a2),%d1
move.w %d1,%d2
lsl.w #4,%d2
move.w 0(%a1,%d2.w),%d3
andi.w #8191,%d3
movea.l %a2,%a3
.Lord_inner:
move.w -2(%a3),%d4
move.w %d4,%d2
lsl.w #4,%d2
move.w 0(%a1,%d2.w),%d5
andi.w #8191,%d5
cmp.w %d3,%d5
bcc.s .Lord_store
move.w %d4,(%a3)
subq.l #2,%a3
cmpa.l %a0,%a3
bne.s .Lord_inner
.Lord_store:
move.w %d1,(%a3)
addq.l #2,%a2
dbra %d0,.Lord_outer
movem.l (%sp)+,%d2-%d5/%a2-%a3
rts
