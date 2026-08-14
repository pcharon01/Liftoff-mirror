/* Immediate */
lda #7
lda #0

/* Zero-page */
adc #5
sta $25
adc #7
lda $25

/* Absolute */
sta $h795
adc #8
lda $h795

/* L-indexed zero-page */
adc #h55
tal
adc #h21
tah
sta L, $hd0
adc #h85
lda L, $hd0
clc

/* L-indexed absolute */
adc #h86
sta L, $h0585
clc
adc #haa
lda L, $h0585

/* H-indexed absolute */
adc #h86
sta H, $h0600
clc
adc #haa
lda H, $h0600

/* L-indexed indirect */
sta (L, $h66)
adc #hAA
lda (L, $h66)

/* H-indexed indirect */
sta H, ($h15)
adc #hFE
lda H, ($h15)

lda #h01
tah

/* Combined */
sta (HL)
adc #h8C
lda (HL)
