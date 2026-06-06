// [에이전트 D 구현] 읽을 범위 드래그 핸들(시작/끝). gesture-handler + reanimated.
// 현재는 스텁. 에이전트 D 가 PanGesture 로 시작/끝 줄 인덱스를 조절하도록 구현.
import { ReactNode } from 'react';
import { View } from 'react-native';

export function RangeHandles({ children }: { children?: ReactNode }) {
  return <View style={{ flex: 1 }}>{children}</View>;
}
