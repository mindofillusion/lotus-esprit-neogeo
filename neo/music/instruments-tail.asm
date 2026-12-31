; Tracker68 / audio68. Each record is delay, trigger mask, voice arguments.
; Pointers refer to immutable descriptors in the fixed area of the M1.
cursor equ 0f83bh
eventmask equ 0f83dh
play:
 ld a,(remain)
 or a
 jr z,read_event
 dec a
 ld (remain),a
 ret
read_event:
 ld hl,(cursor)
 ld a,h
 or l
 jr z,boundary
 ld a,(hl)
 or a
 jr nz,record
boundary:
 call dispatch_music
 ld a,(playing)
 or a
 ret z
 ld bc,00bfh
 call ymb
 ld bc,01001h
 call ym
 ld a,(songid)
 add a,010h
 ld h,a
 ld a,(position)
 ld l,a
 add a,8
 ld (position),a
 jr nz,found
 ld a,(songid)
 inc a
 ld (songid),a
found:
 ld e,(hl)
 inc hl
 ld d,(hl)
 ex de,hl
 ld a,(hl)
record:
 dec a
 ld (remain),a
 inc hl
 ld a,(hl)
 ld (eventmask),a
 inc hl
 ld d,010h
voices:
 rrca
 push af
 call c,start_a
 pop af
 inc d
 ld e,a
 ld a,d
 cp 016h
 ld a,e
 jr nz,voices
 ld a,(eventmask)
 and 03fh
 jr z,lead
 ld b,0
 ld c,a
 call ymb
lead:
 ld a,(eventmask)
 and 0c0h
 jr z,finish
 cp 040h
 jr z,level
 cp 0c0h
 jr z,update
 ld bc,01001h
 call ym
 ld e,(hl)
 inc hl
 ld d,(hl)
 inc hl
 ex de,hl
 ld b,18
 rept 4
 ld c,(hl)
 inc hl
 call ym
 inc b
 endm
 ex de,hl
 ld b,17
 ld c,(hl)
 inc hl
 call ym
update:
 ld b,25
 ld c,(hl)
 inc hl
 call ym
 inc b
 ld c,(hl)
 inc hl
 call ym
level:
 ld b,27
 ld c,(hl)
 inc hl
 call ym
 ld a,(eventmask)
 and 0c0h
 cp 080h
 jr nz,finish
 ld bc,01080h
 call ym
finish:
 ld (cursor),hl
 ret
start_a:
 ld c,(hl)
 inc hl
 ld b,(hl)
 inc hl
 push hl
 ld h,b
 ld l,c
 ld b,d
 rept 4
 ld c,(hl)
 inc hl
 call ymb
 ld a,b
 add a,8
 ld b,a
 endm
 pop hl
 ld a,d
 sub 8
 ld b,a
 ld c,(hl)
 inc hl
 jp ymb
 defs 01000h-$,0
 incbin "segments.bin"
