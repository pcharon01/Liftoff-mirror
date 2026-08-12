lda #7
lda #0

adc #5
sta $25
adc #7
lda $25

sta $h795
adc #8
lda $h795

adc #h55
tal
adc #h21
tah
sta L, $hd0
adc #h85
lda L, $hd0
clc

adc #h86
sta L, $h0585
clc
adc #haa
lda L, $h0585

adc #h86
sta H, $h0600
clc
adc #haa
lda H, $h0600

sta (L, $h66)
adc #hAA
lda (L, $h66)

sta H, ($h15)
adc #hFE
lda H, ($h15)

lda #h01
tah

sta (HL)
adc #h8C
lda (HL)
