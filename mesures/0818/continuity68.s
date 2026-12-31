| Last = z,x,steer,step. Driver stride is 16. Return first bad id or 20.
| Lane bounds keep dx+10 in signed range. One unsigned test covers both sides.
lea LOTUS+16,%a0
lea @LAST,%a1
moveq #0,%d0
.Lcontinuous_next:
move.w (%a0)+,%d1
cmp.w (%a1)+,%d1
blo.s .Lcontinuous_end
move.w (%a0),%d1
sub.w (%a1),%d1
addi.w #10,%d1
cmpi.w #20,%d1
bhi.s .Lcontinuous_end
lea 14(%a0),%a0
addq.l #6,%a1
addq.w #1,%d0
cmpi.w #20,%d0
blo.s .Lcontinuous_next
.Lcontinuous_end:
rts
