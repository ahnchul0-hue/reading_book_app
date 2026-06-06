// OCR 상태 배지. 등록된 책은 항상 OCR 보유(파랑). 미적용은 업로드 거부되어 서재에 존재하지 않음.
import { Text, View } from 'react-native';

export function OcrBadge({ ocr }: { ocr: boolean }) {
  const color = ocr ? '#1565C0' : '#C62828'; // 파랑 / 빨강
  return (
    <View
      style={{
        flexDirection: 'row',
        alignItems: 'center',
        backgroundColor: color,
        borderRadius: 4,
        paddingHorizontal: 4,
        paddingVertical: 1,
      }}
    >
      <Text style={{ color: 'white', fontSize: 9, fontWeight: '700' }}>OCR</Text>
    </View>
  );
}
