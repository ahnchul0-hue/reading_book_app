// [에이전트 D 구현 보강] 재생/일시정지/속도 컨트롤.
import { Pressable, Text, View } from 'react-native';

export function TtsControls({
  playing,
  onPlay,
  onPause,
}: {
  playing: boolean;
  onPlay: () => void;
  onPause: () => void;
}) {
  return (
    <View style={{ flexDirection: 'row', justifyContent: 'center', padding: 12 }}>
      <Pressable
        onPress={playing ? onPause : onPlay}
        style={{
          backgroundColor: '#1565C0',
          paddingHorizontal: 24,
          paddingVertical: 12,
          borderRadius: 8,
        }}
      >
        <Text style={{ color: 'white', fontWeight: '700' }}>{playing ? '일시정지' : '재생'}</Text>
      </Pressable>
    </View>
  );
}
