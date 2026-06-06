// [에이전트 C 구현 보강] 서재 책 카드(표지 + 제목 + OCR 배지).
import { Pressable, Text, View } from 'react-native';

import { Book } from '@/lib/types';

import { OcrBadge } from './OcrBadge';

export function BookCard({ book, onPress }: { book: Book; onPress?: () => void }) {
  return (
    <Pressable onPress={onPress} style={{ width: 120, margin: 8 }}>
      <View
        style={{
          width: 120,
          height: 160,
          backgroundColor: '#Eceff1',
          borderRadius: 6,
          justifyContent: 'flex-end',
          padding: 6,
        }}
      >
        <View style={{ alignSelf: 'flex-start' }}>
          <OcrBadge ocr={book.ocr} />
        </View>
      </View>
      <Text numberOfLines={2} style={{ marginTop: 6, fontSize: 13 }}>
        {book.title}
      </Text>
    </Pressable>
  );
}
