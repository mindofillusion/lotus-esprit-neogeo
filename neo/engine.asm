; Lotus / IR68. Adapted from audio68's NMI protocol and Venturi's
; fixed-bank engine driver. Tracker68 music uses a separate RAM page and timer A.
; Each engine owns two YM2610 FM channels (algorithms 6 and 4) and one SSG
; noise gate. Port 4/5 = P1, 6/7 = P2. Key and SSG always use port 4.
first   equ 0f900h
second  equ 0f910h
; Per player: command, rev, throttle, boost, running, key, noise register,
; pan, ignition countdown, transient, wobble, previous target, valve decay, previous pedal,
; torque trim (TL steps).
seed    equ 0f920h
; audio68 workspace F800..F83F. NMI owns the pending byte only.
include "songs.inc"
pending equ 0f800h
playing equ 0f801h
songid equ 0f802h
position equ 0f803h
remain equ 0f804h
tracks equ 0f807h
org 0
    di
    jp init
    defs 066h-$,0
    push af
    in a,(0)
    cp 1
    jp z,slot
    cp 3
    jp z,reboot
    cp 4
    jr c,ack
    cp 7
    jr c,cue
    cp 16
    jr c,ack
    jr z,stop_both
    bit 7,a
    jr nz,p2
    ld (first),a
    jr ack
p2:
    and 127
    ld (second),a
    jr ack
stop_both:
cue:
    ld (pending),a
    xor a
    ld (first),a
    ld (second),a
ack:
    xor a
    out (0),a
    pop af
    retn
slot:
    di
    ld sp,0ffffh
    call mute
    call silence_music
    ld hl,0fe18h
    ld (0fff0h),hl
    ld hl,0fff0h
    push hl
    ld a,1
    out (0ch),a
    retn
reboot:
    di
    ld sp,0ffffh
    ld hl,init
    push hl
    retn

; B = register, C = data. D selects the register bank.
ym:
    in a,(4)
    rlca
    jr c,ym
    ld a,b
    out (4),a
    nop
    nop
    nop
    nop
    nop
    nop
    ld a,c
    out (5),a
    ret
reg:
    bit 0,d
    jp z,ym
ymb:
busy:
    in a,(4)
    rlca
    jr c,busy
    ld a,b
    out (6),a
    nop
    nop
    nop
    nop
    nop
    nop
    ld a,c
    out (7),a
    ret
mute:
    ld bc,02730h
    call ym
    ld bc,02801h
    call ym
    ld bc,02802h
    call ym
    ld bc,02805h
    call ym
    ld bc,02806h
    call ym
    ld bc,00800h
    call ym
    ld bc,00900h
    call ym
    ld bc,00a00h
    jp ym

init:
    di
    ld sp,0ffffh
    xor a
    out (0),a
    out (0ch),a
    ld hl,pending
    ld (hl),a
    ld de,pending+1
    ld bc,63
    ldir
    ld hl,first
    ld (hl),a
    ld de,first+1
    ld bc,31
    ldir
    ld a,1
    ld (first+5),a
    ld a,5
    ld (second+5),a
    ld a,8
    ld (first+6),a
    inc a
    ld (second+6),a
    ld a,080h
    ld (first+7),a
    ld a,040h
    ld (second+7),a
    ld a,0b9h
    ld (seed),a
    call mute
    ld d,0
    call patch
    inc d
    call patch
    ld bc,00727h       ; tones off, noise only on SSG A and B
    call ym
    ld bc,0060eh
    call ym
    call stop_track
    ld bc,0013fh
    call ymb
    ld bc,0248ch       ; (1024 - 560) * 144 / 8 MHz = 8.352 ms
    call ym
    ld bc,02500h
    call ym
    ld bc,026eeh       ; timer B 8 MHz / (144 * 16 * 18) = 192.90 Hz
    call ym
    ld bc,0273fh
    call ym
    xor a
    out (8),a
wait_tick:
    in a,(4)
    and 3
    jr z,wait_tick
    push af
    rlca
    rlca
    rlca
    rlca
    or 15              ; acknowledge only elapsed timers
    ld c,a
    ld b,027h
    call ym
    pop af
    bit 0,a
    push af
    call nz,music_tick
    pop af
    bit 1,a
    jr z,wait_tick
    ld ix,first
    ld d,0
    call engine
    ld ix,second
    ld d,1
    call engine
    jr wait_tick

patch:
    ld hl,settings
patch_loop:
    ld b,(hl)
    inc hl
    ld a,b
    or a
    ret z
    ld c,(hl)
    inc hl
    call reg
    jr patch_loop
settings:
    ; Register order 1,3,2,4. Algorithm 6: modulated firing pulse
    ; plus the second and third exhaust harmonics. Algorithm 4: two
    ; air tones driven by the turbine shaft, independent of engine rpm.
    db 0b1h,036h,0b2h,02ch,0b5h,0c0h,0b6h,0c0h
    db 031h,0,035h,2,039h,1,03dh,3
    db 032h,1,036h,2,03ah,8,03eh,13
    db 041h,40,045h,127,049h,127,04dh,127
    db 042h,40,046h,34,04ah,127,04eh,127
    db 051h,25,055h,25,059h,22,05dh,22
    db 052h,25,056h,25,05ah,22,05eh,22
    db 061h,0,065h,0,069h,0,06dh,0
    db 062h,0,066h,0,06ah,0,06eh,0
    db 071h,0,075h,0,079h,0,07dh,0
    db 072h,0,076h,0,07ah,0,07eh,0
    db 081h,15,085h,15,089h,14,08dh,14
    db 082h,15,086h,15,08ah,14,08eh,14
    db 0

engine:
    ld a,(ix+0)
    cp 18
    jp c,park
    sub 18
    ld e,0
    cp 55
    jr c,coast
    sub 55
    ld e,24
coast:
    add a,a
    add a,a
    ld h,a
    ld a,(ix+4)
    or a
    jr nz,running
    ; A short starting flare settles back to idle.
    ld (ix+8),0
    ld (ix+1),h
    ld (ix+11),h
    ld (ix+9),0
    ld (ix+12),0
    ld (ix+13),0
    ld (ix+14),3
    ld (ix+2),e
    ld a,h
    or a
    jr z,crank
    cp 60
    jr nz,running
crank:
    ld (ix+8),58
    ld (ix+1),9
    ld (ix+2),10
running:
    ld a,(ix+8)
    or a
    jr z,transient
    dec (ix+8)
    ld h,33
    ld e,15
    cp 41
    jr c,transient
    ld h,3
transient:
    ; A sudden fall in target rpm under power unloads the exhaust.
    ld a,(ix+11)
    sub h
    jr c,steady
    cp 30
    jr c,steady
    ld (ix+9),16
steady:
    ld (ix+11),h
    ld a,(ix+9)
    or a
    jr z,slew
    dec (ix+9)
    ld e,0
slew:
    ; Discharge only when a loaded engine cuts power. A gear change
    ; produces a shorter puff than lifting off at full boost.
    ld a,e
    or a
    jr nz,pedal
    ld a,(ix+13)
    or a
    jr z,pedal
    ld a,(ix+3)
    cp 32
    jr c,pedal
    srl a
    ld b,a
    ld a,(ix+9)
    or a
    jr z,dump
    srl b
dump:
    ld (ix+12),b
pedal:
    ld (ix+13),e
    ; Smooth rpm at the sound chip clock, including lift and shifts.
    ld a,(ix+1)
    sub h
    jr z,load
    jr c,rise
    cp 4
    jr c,down
    dec (ix+1)
    dec (ix+1)
down:
    dec (ix+1)
    jr load
rise:
    inc (ix+1)
    cp 0fdh
    jr nc,load
    inc (ix+1)
load:
    ld a,(ix+2)
    cp e
    jr z,spool
    jr c,open
    dec (ix+2)
    jr spool
open:
    inc (ix+2)
spool:
    ; The SE curve contains a turbine target from shaft power and
    ; exhaust attenuation from torque, at each interpolated rpm.
    ld l,(ix+1)
    ld h,0
    add hl,hl
    ld bc,curve
    add hl,bc
    ld c,(hl)
    inc hl
    ld b,(hl)
    ld a,(ix+2)
    cp 12
    jr nc,loaded
    ; No boost with the pedal up. Ease the timbre back to neutral.
    ld c,0
    ld b,3
loaded:
    ld a,(ix+14)
    cp b
    jr z,request
    jr c,soften
    dec (ix+14)
    jr request
soften:
    inc (ix+14)
request:
    ld l,c
coasting:
    ld a,(ix+3)
    cp l
    jr z,tune
    jr c,boost
    dec (ix+3)
    jr tune
boost:
    inc (ix+3)
tune:
    ; Block 3. F-number 166..1104, two firings per revolution.
    ; Decouple low-speed jitter from the inertia of the turbo.
    ld a,(seed)
    srl a
    jr nc,random
    xor 0b8h
random:
    ld (seed),a
    and 7
    ld (ix+10),a
    ld l,(ix+1)
    ld h,0
    add hl,hl
    add hl,hl
    ld a,(ix+1)
    srl a
    srl a
    ld c,a
    ld b,0
    add hl,bc
    srl c
    srl c
    add hl,bc
    ld bc,166
    add hl,bc
    ld c,(ix+10)
    ld b,0
    add hl,bc
    ld a,h
    or 24
    ld c,a
    ld b,0a5h
    call reg
    ld c,l
    ld b,0a1h
    call reg

    ; Turbine fundamental ~0.82 to 2.58 kHz, plus a softer upper band.
    ld l,(ix+3)
    ld h,0
    add hl,hl
    add hl,hl
    add hl,hl
    ld bc,484
    add hl,bc
    ld a,h
    or 24
    ld c,a
    ld b,0a6h
    call reg
    ld c,l
    ld b,0a2h
    call reg
    ld c,0c0h
    ld a,(second)
    or a
    jr z,pan
    ld c,(ix+7)
pan:
    ld b,0b5h
    call reg
    ld b,0b6h
    call reg

    ld a,(ix+2)
    srl a
    ld e,a
    ld a,(ix+1)
    srl a
    srl a
    srl a
    srl a
    ld l,a
    ; Back off the modulation above 3,500 rpm, leaving the firing pulse.
    sub 5
    jr nc,smooth
    xor a
smooth:
    add a,a
    add a,a
    add a,46
    sub e
    ld c,a
    ld b,041h
    call reg
    ld a,17
    add a,(ix+14)
    add a,l
    sub e
    add a,9       ; -6.75 dB on the combustion carriers
    ld c,a
    ld b,045h
    call reg
    ld a,32
    add a,(ix+14)
    sub e
    sub l
    sub l
    jr c,level_min
    cp 6
    jr nc,level_ok
level_min:
    ld a,6
level_ok:
    add a,9       ; -6.75 dB on the combustion carriers
    ld c,a
    ld b,049h
    call reg
    ld a,l
    add a,l
    add a,17
    add a,(ix+14)
    sub e
    add a,9       ; -6.75 dB on the combustion carriers
    ld c,a
    ld b,04dh
    call reg
    ; Turbine whistle grows under boost, decays even if revs stay high.
    ld a,(ix+3)
    srl a
    ld c,a
    or a
    jr nz,spinning
    ; At rest mute both turbine carriers. TL is only seven bits.
    ld a,122
    jr whistle
spinning:
    ld a,c
    srl a
    srl a
    add a,69
    sub c
    cp 29
    jr nc,whistle
    ld a,29
whistle:
    add a,5
    ld c,a
    ld b,04ah
    call reg
    ld a,c
    add a,11
    ; A value of 132 would wrap to TL 4, holding a loud fixed note.
    cp 128
    jr c,upper_tone
    ld a,127
upper_tone:
    ld c,a
    ld b,04eh
    call reg
    ; Shared noise generator, per-engine valve and intake envelopes.
    ld a,(ix+3)
    srl a
    srl a
    srl a
    srl a
    srl a
    ld l,a
    ld a,(ix+2)
    srl a
    srl a
    srl a
    add a,2
    add a,l
    ld c,a
    ld a,(ix+12)
    or a
    jr z,hiss
    dec (ix+12)
    cp 8
    jr nc,release_hiss
    ; Let the last 40 ms decay gently back to the intake level.
    add a,2
    jr limit_hiss
release_hiss:
    srl a
    srl a
    srl a
    add a,8
    cp 13
    jr c,limit_hiss
    ld a,13
limit_hiss:
    cp c
    jr c,hiss
    ld c,a
hiss:
    ld a,c
    sub 3          ; preserve relief-valve contour under the music
    jr nc,hiss_level
    xor a
hiss_level:
    ld c,a
    ld b,(ix+6)
    call ym
    ld a,(ix+4)
    or a
    ret nz
    ld (ix+4),1
    ld a,(ix+5)
    or 0f0h
    jr key
park:
    ld a,(ix+4)
    or a
    ret z
    xor a
    ld (ix+4),a
    ld (ix+3),a
    ld b,(ix+6)
    ld c,0
    call ym
    ld a,(ix+5)
key:
    ld b,028h
    ld c,a
    call ym
    inc c
    jp ym

; 217 pairs of synthesis parameters, no PCM.
curve:
    incbin "motor.bin"


; Timed commands avoid any YM access in the NMI handler.
music_tick:
    ld a,(pending)
    or a
    jr z,continue_track
    ld e,a
    xor a
    ld (pending),a
    ld a,e
    cp 16
    jr z,stop_track
    cp 6
    jr z,pause_track
    push af
    call stop_track
    pop af
    cp 5
    jr nz,start_day
    ld a,night_entry
    ld (position),a
start_day:
    ld a,1
    ld (playing),a
    jp play
continue_track:
    ld a,(playing)
    or a
    jr z,maybe_resume
    ; PARK=17. Wait for the second driver if active. Trigger E1 at
    ; the next compatible marker only after the last driver finishes.
    ld a,(first)
    cp 17
    jp nz,play
    ld a,(second)
    cp 18
    jp nc,play
    ld a,29
    call arm_music
    jp play
maybe_resume:
    ld a,(first)
    or a
    ret z
    call unpause_music
    ret
pause_track:
    ld a,(playing)
    or a
    ret z
    ld (music_paused),a
    xor a
    ld (playing),a
    jr silence_music
stop_track:
    call reset_music
    xor a
    ld (playing),a
    ld (songid),a
    ld (position),a
    ld (remain),a
    ld (cursor),a
    ld (cursor+1),a
silence_music:
    ld bc,000bfh
    call ymb
    ld bc,01001h
    jp ym
release_ext:
    ret

include "instruments-tail.asm"
defs 01400h-$,0
incbin "instruments.bin"
