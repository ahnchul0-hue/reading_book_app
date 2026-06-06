import { useQuery } from '@tanstack/react-query';
import { useLocalSearchParams } from 'expo-router';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ActivityIndicator,
  LayoutChangeEvent,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  View,
} from 'react-native';

import { RangeHandles } from '@/components/RangeHandles';
import { TtsControls } from '@/components/TtsControls';
import { getBookText, saveRange } from '@/lib/api';
import { splitSentences, TtsPlayer } from '@/lib/tts';
import { BookLine } from '@/lib/types';
import { useAuth } from '@/store/auth';

const PRIMARY = '#1565C0';

export default function ReaderScreen() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const token = useAuth((s) => s.token) ?? '';

  const { data, isLoading, isError } = useQuery({
    queryKey: ['bookText', id],
    queryFn: () => getBookText(token, id),
    enabled: !!token && !!id,
  });

  const lines: BookLine[] = useMemo(() => data?.lines ?? [], [data]);

  const [startIdx, setStartIdx] = useState(0);
  const [endIdx, setEndIdx] = useState(0);
  const [excluded, setExcluded] = useState<Set<string>>(new Set());
  const [rate, setRate] = useState(1.0);
  const [playing, setPlaying] = useState(false);
  const [currentLineId, setCurrentLineId] = useState<string | null>(null);
  const [layouts, setLayouts] = useState<({ y: number; h: number } | undefined)[]>([]);
  const [scrollEnabled, setScrollEnabled] = useState(true);

  const playerRef = useRef<TtsPlayer | null>(null);
  const chunkLineIdsRef = useRef<string[]>([]);
  const initializedRef = useRef(false);
  const dirtyRef = useRef(true); // 재생 청크 재생성 필요 여부
  const resumeIdxRef = useRef<number | null>(null);

  // 데이터 로드 시 범위/제외/속도 초기화(+prefs 복원).
  // async(react-query) 데이터로 편집가능 상태를 1회 초기화하는 정당한 패턴이라 규칙 비활성화.
  /* eslint-disable react-hooks/set-state-in-effect */
  useEffect(() => {
    if (!data || initializedRef.current) return;
    const ls = data.lines;
    if (ls.length === 0) return;

    const initialExcluded = new Set<string>(ls.filter((l) => l.isNoise).map((l) => l.id));

    let s = 0;
    let e = ls.length - 1;
    const prefs = data.prefs;
    if (prefs) {
      if (prefs.startPage != null && prefs.startLine != null) {
        const found = ls.findIndex(
          (l) => l.page === prefs.startPage && l.lineIdx === prefs.startLine,
        );
        if (found >= 0) s = found;
      }
      if (prefs.endPage != null && prefs.endLine != null) {
        const found = ls.findIndex((l) => l.page === prefs.endPage && l.lineIdx === prefs.endLine);
        if (found >= 0) e = found;
      }
      if (prefs.excludedLineIds && prefs.excludedLineIds.length > 0) {
        initialExcluded.clear();
        prefs.excludedLineIds.forEach((x) => initialExcluded.add(x));
      }
      if (typeof prefs.rate === 'number') setRate(prefs.rate);
    }
    if (s > e) e = s; // 범위 교차 방지
    setStartIdx(s);
    setEndIdx(e);
    setExcluded(initialExcluded);
    initializedRef.current = true;
  }, [data]);
  /* eslint-enable react-hooks/set-state-in-effect */

  // 측정된 줄 위치 → tops/bottoms (hole 없는 완전 측정일 때만)
  const { tops, bottoms } = useMemo(() => {
    const complete =
      lines.length > 0 && layouts.length === lines.length && layouts.every((l) => l !== undefined);
    if (!complete) return { tops: [] as number[], bottoms: [] as number[] };
    const t: number[] = [];
    const b: number[] = [];
    for (const l of layouts) {
      t.push(l!.y);
      b.push(l!.y + l!.h);
    }
    return { tops: t, bottoms: b };
  }, [layouts, lines.length]);

  const onRowLayout = (index: number) => (e: LayoutChangeEvent) => {
    const { y, height } = e.nativeEvent.layout;
    setLayouts((prev) => {
      const next = prev.slice();
      next[index] = { y, h: height };
      return next;
    });
  };

  const activeLines = useMemo(
    () => lines.filter((l, i) => i >= startIdx && i <= endIdx && !excluded.has(l.id)),
    [lines, startIdx, endIdx, excluded],
  );

  const buildChunks = useCallback(() => {
    const chunks: string[] = [];
    const map: string[] = [];
    for (const l of activeLines) {
      for (const p of splitSentences(l.text)) {
        chunks.push(p);
        map.push(l.id);
      }
    }
    chunkLineIdsRef.current = map;
    return chunks;
  }, [activeLines]);

  const makePlayer = useCallback(
    () =>
      new TtsPlayer(
        { rate },
        {
          onIndex: (i) => setCurrentLineId(chunkLineIdsRef.current[i] ?? null),
          onDone: () => {
            setPlaying(false);
            setCurrentLineId(null);
            resumeIdxRef.current = null;
          },
          onError: () => {
            setPlaying(false);
            setCurrentLineId(null);
          },
        },
      ),
    [rate],
  );

  const play = () => {
    // 일시정지 후 재개(청크 변경 없을 때)
    if (playerRef.current && !dirtyRef.current && resumeIdxRef.current != null) {
      playerRef.current.setOptions({ rate });
      playerRef.current.start(resumeIdxRef.current);
      resumeIdxRef.current = null;
      setPlaying(true);
      return;
    }
    const chunks = buildChunks();
    if (chunks.length === 0) return;
    const player = makePlayer();
    playerRef.current?.stop();
    playerRef.current = player;
    player.setChunks(chunks);
    player.start(0);
    dirtyRef.current = false;
    setPlaying(true);
  };

  const pause = () => {
    const p = playerRef.current;
    if (p) {
      resumeIdxRef.current = p.currentIndex;
      p.pause();
    }
    setPlaying(false);
  };

  const onRateChange = (r: number) => {
    setRate(r);
    const p = playerRef.current;
    if (p && playing) {
      const idx = p.currentIndex;
      p.setOptions({ rate: r });
      p.pause();
      p.start(idx); // 현재 줄부터 새 속도로 재생
    }
  };

  // 범위/제외 변경 시: 재생 청크 무효화(+재생 중이면 정지)
  useEffect(() => {
    dirtyRef.current = true;
    resumeIdxRef.current = null;
    if (playerRef.current?.isPlaying) {
      playerRef.current.stop();
      setPlaying(false);
      setCurrentLineId(null);
    }
  }, [activeLines]);

  useEffect(() => {
    return () => {
      playerRef.current?.stop();
    };
  }, []);

  // 범위/제외/속도 변경 시 디바운스 저장
  useEffect(() => {
    if (!initializedRef.current || lines.length === 0) return;
    const t = setTimeout(() => {
      const s = lines[startIdx];
      const e = lines[endIdx];
      if (!s || !e) return;
      void saveRange(token, id, {
        startPage: s.page,
        startLine: s.lineIdx,
        endPage: e.page,
        endLine: e.lineIdx,
        excludedLineIds: Array.from(excluded),
        rate,
      }).catch(() => {});
    }, 800);
    return () => clearTimeout(t);
  }, [startIdx, endIdx, excluded, rate, lines, token, id]);

  const toggleLine = (lineId: string) => {
    setExcluded((prev) => {
      const next = new Set(prev);
      if (next.has(lineId)) next.delete(lineId);
      else next.add(lineId);
      return next;
    });
  };

  if (isLoading) {
    return (
      <View style={styles.center}>
        <ActivityIndicator color={PRIMARY} />
      </View>
    );
  }
  if (isError || lines.length === 0) {
    return (
      <View style={styles.center}>
        <Text style={styles.errorText}>본문을 불러올 수 없습니다.</Text>
      </View>
    );
  }

  return (
    <View style={styles.container}>
      <View style={styles.hint}>
        <Text style={styles.hintText}>
          좌측 핸들을 드래그해 읽을 범위를 조절하세요. 줄을 탭하면 제외/포함됩니다.
        </Text>
      </View>

      <ScrollView contentContainerStyle={styles.scroll} scrollEnabled={scrollEnabled}>
        <View style={styles.content}>
          {lines.map((line, i) => {
            const inRange = i >= startIdx && i <= endIdx;
            const dimmed = !inRange || excluded.has(line.id);
            const isCurrent = line.id === currentLineId;
            return (
              <Pressable
                key={line.id}
                onPress={() => toggleLine(line.id)}
                onLayout={onRowLayout(i)}
              >
                <Text
                  style={[
                    styles.line,
                    dimmed && styles.lineDim,
                    line.isNoise && styles.lineNoise,
                    isCurrent && styles.lineCurrent,
                  ]}
                >
                  {line.text}
                </Text>
              </Pressable>
            );
          })}

          {tops.length > 0 && (
            <RangeHandles
              tops={tops}
              bottoms={bottoms}
              start={startIdx}
              end={endIdx}
              onChange={(s, e) => {
                setStartIdx(s);
                setEndIdx(e);
              }}
              onDragStart={() => setScrollEnabled(false)}
              onDragEnd={() => setScrollEnabled(true)}
            />
          )}
        </View>
      </ScrollView>

      <TtsControls
        playing={playing}
        onPlay={play}
        onPause={pause}
        rate={rate}
        onRateChange={onRateChange}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#fff' },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  errorText: { color: '#90A4AE', fontSize: 15 },
  hint: { backgroundColor: '#E8F0FE', paddingHorizontal: 16, paddingVertical: 8 },
  hintText: { color: '#1565C0', fontSize: 12 },
  scroll: { paddingVertical: 12 },
  content: { paddingLeft: 28, paddingRight: 16, position: 'relative' },
  line: { fontSize: 17, lineHeight: 28, color: '#212121', paddingVertical: 4 },
  lineDim: { color: '#B0BEC5' },
  lineNoise: { fontStyle: 'italic' },
  lineCurrent: { backgroundColor: '#E3F2FD', color: '#0D47A1' },
});
