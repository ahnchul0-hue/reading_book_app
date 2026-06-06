// 서재 책 카드(표지 + 제목 + OCR 배지 + 페이지수).
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Book } from '@/lib/types';

import { OcrBadge } from './OcrBadge';

export function BookCard({
  book,
  onPress,
  onLongPress,
}: {
  book: Book;
  onPress?: () => void;
  onLongPress?: () => void;
}) {
  return (
    <Pressable style={styles.wrap} onPress={onPress} onLongPress={onLongPress}>
      <View style={styles.cover}>
        <View style={styles.badge}>
          <OcrBadge ocr={book.ocr} />
        </View>
        <Text style={styles.coverTitle} numberOfLines={4}>
          {book.title}
        </Text>
      </View>
      <Text numberOfLines={2} style={styles.title}>
        {book.title}
      </Text>
      <Text style={styles.meta}>{book.pageCount}쪽</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  wrap: { flex: 1, margin: 8, maxWidth: '46%' },
  cover: {
    aspectRatio: 3 / 4,
    backgroundColor: '#ECEFF1',
    borderRadius: 8,
    padding: 8,
    justifyContent: 'center',
    overflow: 'hidden',
  },
  badge: { position: 'absolute', top: 6, left: 6 },
  coverTitle: { fontSize: 14, fontWeight: '700', color: '#546E7A', textAlign: 'center' },
  title: { marginTop: 8, fontSize: 13, fontWeight: '600', color: '#263238' },
  meta: { marginTop: 2, fontSize: 11, color: '#90A4AE' },
});
