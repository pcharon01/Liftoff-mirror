adc #5
sta $25
adc #7
lda $25

sta $h795
adc #8
lda $h795

adc #h76
tal
sta L, $hd0
adc #h85
lda L, $hd0
