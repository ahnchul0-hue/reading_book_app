// 재생/일시정지 + 속도 컨트롤 바.
import { Pressable, StyleSheet, Text, View } from 'react-native';

const PRIMARY = '#1565C0';
const RATES = [0.75, 1.0, 1.25, 1.5];

export function TtsControls({
  playing,
  onPlay,
  onPause,
  rate,
  onRateChange,
}: {
  playing: boolean;
  onPlay: () => void;
  onPause: () => void;
  rate: number;
  onRateChange: (r: number) => void;
}) {
  return (
    <View style={styles.bar}>
      <View style={styles.rates}>
        {RATES.map((r) => (
          <Pressable
            key={r}
            style={[styles.chip, rate === r && styles.chipActive]}
            onPress={() => onRateChange(r)}
          >
            <Text style={[styles.chipText, rate === r && styles.chipTextActive]}>{r}x</Text>
          </Pressable>
        ))}
      </View>
      <Pressable style={styles.playBtn} onPress={playing ? onPause : onPlay}>
        <Text style={styles.playBtnText}>{playing ? '⏸  일시정지' : '▶  재생'}</Text>
      </Pressable>
    </View>
  );
}

const styles = StyleSheet.create({
  bar: {
    borderTopWidth: 1,
    borderTopColor: '#ECEFF1',
    backgroundColor: '#fff',
    paddingHorizontal: 16,
    paddingTop: 10,
    paddingBottom: 8,
  },
  rates: { flexDirection: 'row', justifyContent: 'center', marginBottom: 10 },
  chip: {
    paddingHorizontal: 12,
    paddingVertical: 5,
    borderRadius: 14,
    borderWidth: 1,
    borderColor: '#CFD8DC',
    marginHorizontal: 4,
  },
  chipActive: { backgroundColor: PRIMARY, borderColor: PRIMARY },
  chipText: { color: '#607D8B', fontSize: 12 },
  chipTextActive: { color: '#fff', fontWeight: '700' },
  playBtn: {
    backgroundColor: PRIMARY,
    borderRadius: 10,
    paddingVertical: 14,
    alignItems: 'center',
  },
  playBtnText: { color: '#fff', fontSize: 16, fontWeight: '700' },
});
