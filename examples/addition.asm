adc #5
adc #hFA
adc #1
adc #1
adc #hFF

lda #7
sta $25

lda #2
clc
adc $25

lda #18
sta $1256

lda #2
adc $1256
