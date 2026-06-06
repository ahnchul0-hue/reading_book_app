// 읽을 범위(시작/끝) 드래그 핸들. 본문 줄 위에 겹쳐 표시되는 좌측 레일 + 두 개의 드래그 노브.
// 시작 노브는 각 줄의 top, 끝 노브는 각 줄의 bottom 에 스냅한다(변수 높이 줄에서도 정확).
// Expo Go 안정성을 위해 코어 PanResponder 사용(reanimated worklet 의존 없음).
//
// react-hooks/refs 비활성화 사유: PanResponder 는 제스처 중 안정적으로 유지돼야 하므로
// 1회만 생성(지연 init ref)하고, 콜백 내부에서 최신 props 를 ref(latest)로 읽는다.
// 이는 명령형 핸들러의 표준 패턴이며 react-compiler 규칙과만 충돌한다(실제 버그 아님).
/* eslint-disable react-hooks/refs */
import { useEffect, useRef } from 'react';
import { PanResponder, PanResponderInstance, StyleSheet, View } from 'react-native';

const PRIMARY = '#1565C0';
const KNOB = 28;

function nearestIndex(targetY: number, ys: number[]): number {
  let best = 0;
  let bestD = Infinity;
  for (let i = 0; i < ys.length; i++) {
    const d = Math.abs(ys[i] - targetY);
    if (d < bestD) {
      bestD = d;
      best = i;
    }
  }
  return best;
}

export function RangeHandles({
  tops,
  bottoms,
  start,
  end,
  onChange,
  onDragStart,
  onDragEnd,
}: {
  tops: number[]; // 각 줄 top y (길이 = 줄수)
  bottoms: number[]; // 각 줄 bottom y (길이 = 줄수)
  start: number;
  end: number;
  onChange: (start: number, end: number) => void;
  onDragStart?: () => void;
  onDragEnd?: () => void;
}) {
  const latest = useRef({ tops, bottoms, start, end, onChange, onDragStart, onDragEnd });
  useEffect(() => {
    latest.current = { tops, bottoms, start, end, onChange, onDragStart, onDragEnd };
  });
  const baseY = useRef(0);
  const pans = useRef<{ start: PanResponderInstance; end: PanResponderInstance } | null>(null);

  if (!pans.current) {
    pans.current = {
      start: PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderGrant: () => {
          baseY.current = latest.current.tops[latest.current.start] ?? 0;
          latest.current.onDragStart?.();
        },
        onPanResponderMove: (_e, g) => {
          const { tops: t, end: e2, onChange: cb } = latest.current;
          let idx = nearestIndex(baseY.current + g.dy, t);
          if (idx > e2) idx = e2;
          if (idx < 0) idx = 0;
          cb(idx, e2);
        },
        onPanResponderRelease: () => latest.current.onDragEnd?.(),
        onPanResponderTerminate: () => latest.current.onDragEnd?.(),
      }),
      end: PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderGrant: () => {
          baseY.current = latest.current.bottoms[latest.current.end] ?? 0;
          latest.current.onDragStart?.();
        },
        onPanResponderMove: (_e, g) => {
          const { bottoms: b, start: s2, onChange: cb } = latest.current;
          let idx = nearestIndex(baseY.current + g.dy, b);
          if (idx < s2) idx = s2;
          if (idx > b.length - 1) idx = b.length - 1;
          cb(s2, idx);
        },
        onPanResponderRelease: () => latest.current.onDragEnd?.(),
        onPanResponderTerminate: () => latest.current.onDragEnd?.(),
      }),
    };
  }

  if (tops.length === 0 || tops.length !== bottoms.length) return null;
  if (start < 0 || end < 0 || start >= tops.length || end >= bottoms.length) return null;

  const startY = tops[start];
  const endY = bottoms[end];
  const { start: startPan, end: endPan } = pans.current;

  return (
    <View pointerEvents="box-none" style={StyleSheet.absoluteFill}>
      <View style={[styles.rail, { top: startY, height: Math.max(endY - startY, 0) }]} />
      <View
        style={[styles.knob, { top: startY - KNOB / 2 }]}
        {...startPan.panHandlers}
        hitSlop={{ top: 14, bottom: 14, left: 14, right: 14 }}
      />
      <View
        style={[styles.knob, { top: endY - KNOB / 2 }]}
        {...endPan.panHandlers}
        hitSlop={{ top: 14, bottom: 14, left: 14, right: 14 }}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  rail: {
    position: 'absolute',
    left: 9,
    width: 4,
    backgroundColor: PRIMARY,
    borderRadius: 2,
    opacity: 0.5,
  },
  knob: {
    position: 'absolute',
    left: -3,
    width: KNOB,
    height: KNOB,
    borderRadius: KNOB / 2,
    backgroundColor: PRIMARY,
    borderWidth: 3,
    borderColor: '#fff',
    shadowColor: '#000',
    shadowOpacity: 0.25,
    shadowRadius: 3,
    shadowOffset: { width: 0, height: 1 },
    elevation: 3,
  },
});
