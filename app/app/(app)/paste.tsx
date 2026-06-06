import { useEffect, useRef, useState } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, TextInput, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { splitSentences, TtsPlayer } from '@/lib/tts';

const PRIMARY = '#1565C0';
const RATES = [0.75, 1.0, 1.25, 1.5];

export default function PasteScreen() {
  const insets = useSafeAreaInsets();
  const [text, setText] = useState('');
  const [playing, setPlaying] = useState(false);
  const [rate, setRate] = useState(1.0);
  const playerRef = useRef<TtsPlayer | null>(null);

  useEffect(() => {
    return () => {
      playerRef.current?.stop();
    };
  }, []);

  const onPlay = () => {
    const chunks = splitSentences(text);
    if (chunks.length === 0) return;
    const player = new TtsPlayer(
      { rate },
      {
        onDone: () => setPlaying(false),
        onError: () => setPlaying(false),
      },
    );
    playerRef.current?.stop();
    playerRef.current = player;
    player.setChunks(chunks);
    player.start();
    setPlaying(true);
  };

  const onStop = () => {
    playerRef.current?.stop();
    setPlaying(false);
  };

  const onClear = () => {
    onStop();
    setText('');
  };

  const canPlay = text.trim().length > 0;

  return (
    <View style={[styles.container, { paddingBottom: insets.bottom }]}>
      <TextInput
        style={styles.input}
        placeholder="여기에 읽을 텍스트를 붙여넣으세요."
        multiline
        textAlignVertical="top"
        value={text}
        onChangeText={setText}
      />

      <View style={styles.rateRow}>
        <Text style={styles.rateLabel}>속도</Text>
        <ScrollView horizontal showsHorizontalScrollIndicator={false}>
          {RATES.map((r) => (
            <Pressable
              key={r}
              style={[styles.rateChip, rate === r && styles.rateChipActive]}
              onPress={() => setRate(r)}
            >
              <Text style={[styles.rateChipText, rate === r && styles.rateChipTextActive]}>
                {r}x
              </Text>
            </Pressable>
          ))}
        </ScrollView>
      </View>

      <View style={styles.controls}>
        <Pressable style={styles.clearBtn} onPress={onClear}>
          <Text style={styles.clearBtnText}>지우기</Text>
        </Pressable>
        <Pressable
          style={[styles.playBtn, !canPlay && styles.disabled]}
          onPress={playing ? onStop : onPlay}
          disabled={!canPlay}
        >
          <Text style={styles.playBtnText}>{playing ? '정지' : '재생'}</Text>
        </Pressable>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#fff', padding: 16 },
  input: {
    flex: 1,
    borderWidth: 1,
    borderColor: '#E0E0E0',
    borderRadius: 10,
    padding: 14,
    fontSize: 16,
    lineHeight: 24,
    backgroundColor: '#FAFAFA',
  },
  rateRow: { flexDirection: 'row', alignItems: 'center', marginTop: 12 },
  rateLabel: { fontSize: 13, color: '#607D8B', marginRight: 8 },
  rateChip: {
    paddingHorizontal: 14,
    paddingVertical: 6,
    borderRadius: 16,
    borderWidth: 1,
    borderColor: '#CFD8DC',
    marginRight: 8,
  },
  rateChipActive: { backgroundColor: PRIMARY, borderColor: PRIMARY },
  rateChipText: { color: '#607D8B', fontSize: 13 },
  rateChipTextActive: { color: '#fff', fontWeight: '700' },
  controls: { flexDirection: 'row', marginTop: 14, gap: 12 },
  clearBtn: {
    paddingVertical: 14,
    paddingHorizontal: 20,
    borderRadius: 8,
    borderWidth: 1,
    borderColor: '#CFD8DC',
    alignItems: 'center',
    justifyContent: 'center',
  },
  clearBtnText: { color: '#607D8B', fontWeight: '600' },
  playBtn: {
    flex: 1,
    backgroundColor: PRIMARY,
    borderRadius: 8,
    paddingVertical: 14,
    alignItems: 'center',
    justifyContent: 'center',
  },
  playBtnText: { color: '#fff', fontSize: 16, fontWeight: '700' },
  disabled: { opacity: 0.5 },
});
