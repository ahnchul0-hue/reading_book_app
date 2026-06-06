import { useQuery, useQueryClient } from '@tanstack/react-query';
import * as DocumentPicker from 'expo-document-picker';
import { useNavigation, useRouter } from 'expo-router';
import { useLayoutEffect, useState } from 'react';
import {
  ActivityIndicator,
  Alert,
  FlatList,
  Pressable,
  RefreshControl,
  StyleSheet,
  Text,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { BookCard } from '@/components/BookCard';
import { deleteBook, listBooks, uploadBook } from '@/lib/api';
import { ApiError, Book } from '@/lib/types';
import { useAuth } from '@/store/auth';

const PRIMARY = '#1565C0';

function stripExt(name: string): string {
  return name.replace(/\.[^/.]+$/, '');
}

export default function LibraryScreen() {
  const router = useRouter();
  const navigation = useNavigation();
  const insets = useSafeAreaInsets();
  const queryClient = useQueryClient();
  const token = useAuth((s) => s.token);
  const logout = useAuth((s) => s.logout);

  const [uploading, setUploading] = useState(false);

  const { data, isLoading, refetch, isRefetching } = useQuery({
    queryKey: ['books'],
    queryFn: () => listBooks(token ?? ''),
    enabled: !!token,
  });

  useLayoutEffect(() => {
    navigation.setOptions({
      headerRight: () => (
        <Pressable
          onPress={async () => {
            await logout();
            router.replace('/(auth)/login');
          }}
          hitSlop={8}
        >
          <Text style={styles.logout}>로그아웃</Text>
        </Pressable>
      ),
    });
  }, [navigation, logout, router]);

  const onAddPdf = async () => {
    const res = await DocumentPicker.getDocumentAsync({
      type: 'application/pdf',
      copyToCacheDirectory: true,
    });
    if (res.canceled || !res.assets?.[0]) return;
    const asset = res.assets[0];
    setUploading(true);
    try {
      await uploadBook(
        token ?? '',
        { uri: asset.uri, name: asset.name, mimeType: asset.mimeType ?? 'application/pdf' },
        stripExt(asset.name),
      );
      await queryClient.invalidateQueries({ queryKey: ['books'] });
    } catch (e) {
      const code = e instanceof ApiError ? e.code : '';
      if (code === 'E_NO_TEXT_LAYER') {
        Alert.alert('등록 불가', 'OCR이 적용되지 않은 PDF입니다.\n등록할 수 없습니다.');
      } else if (code === 'E_NETWORK') {
        Alert.alert('연결 실패', '서버에 연결할 수 없습니다.');
      } else {
        Alert.alert('오류', 'PDF 등록 중 오류가 발생했습니다.');
      }
    } finally {
      setUploading(false);
    }
  };

  const onDelete = (book: Book) => {
    Alert.alert('삭제', `"${book.title}"을(를) 삭제할까요?`, [
      { text: '취소', style: 'cancel' },
      {
        text: '삭제',
        style: 'destructive',
        onPress: async () => {
          try {
            await deleteBook(token ?? '', book.id);
            await queryClient.invalidateQueries({ queryKey: ['books'] });
          } catch {
            Alert.alert('오류', '삭제 중 오류가 발생했습니다.');
          }
        },
      },
    ]);
  };

  const books = data?.books ?? [];

  return (
    <View style={styles.container}>
      <Pressable style={styles.pasteBtn} onPress={() => router.push('/(app)/paste')}>
        <Text style={styles.pasteBtnText}>＋ 텍스트 붙여넣어 읽기</Text>
      </Pressable>

      {isLoading ? (
        <View style={styles.center}>
          <ActivityIndicator color={PRIMARY} />
        </View>
      ) : (
        <FlatList
          data={books}
          keyExtractor={(b) => b.id}
          numColumns={2}
          contentContainerStyle={styles.grid}
          columnWrapperStyle={styles.row}
          refreshControl={<RefreshControl refreshing={isRefetching} onRefresh={refetch} />}
          renderItem={({ item }) => (
            <BookCard
              book={item}
              onPress={() => router.push(`/(app)/reader/${item.id}`)}
              onLongPress={() => onDelete(item)}
            />
          )}
          ListEmptyComponent={
            <View style={styles.empty}>
              <Text style={styles.emptyText}>서재가 비어 있습니다.</Text>
              <Text style={styles.emptySub}>아래 + 버튼으로 PDF를 추가하세요.</Text>
            </View>
          }
        />
      )}

      <Pressable
        style={[styles.fab, { bottom: insets.bottom + 24 }]}
        onPress={onAddPdf}
        disabled={uploading}
      >
        {uploading ? <ActivityIndicator color="#fff" /> : <Text style={styles.fabText}>＋</Text>}
      </Pressable>
    </View>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: '#F5F6F8' },
  center: { flex: 1, alignItems: 'center', justifyContent: 'center' },
  pasteBtn: {
    margin: 12,
    backgroundColor: '#fff',
    borderRadius: 10,
    paddingVertical: 14,
    alignItems: 'center',
    borderWidth: 1,
    borderColor: '#E0E0E0',
  },
  pasteBtnText: { color: PRIMARY, fontWeight: '700', fontSize: 15 },
  grid: { paddingHorizontal: 8, paddingBottom: 120, flexGrow: 1 },
  row: { justifyContent: 'flex-start' },
  empty: { flex: 1, alignItems: 'center', justifyContent: 'center', paddingTop: 80 },
  emptyText: { fontSize: 16, color: '#607D8B', fontWeight: '600' },
  emptySub: { fontSize: 13, color: '#90A4AE', marginTop: 6 },
  fab: {
    position: 'absolute',
    right: 24,
    width: 56,
    height: 56,
    borderRadius: 28,
    backgroundColor: PRIMARY,
    alignItems: 'center',
    justifyContent: 'center',
    shadowColor: '#000',
    shadowOpacity: 0.2,
    shadowRadius: 6,
    shadowOffset: { width: 0, height: 3 },
    elevation: 4,
  },
  fabText: { color: '#fff', fontSize: 28, lineHeight: 32, fontWeight: '300' },
  logout: { color: PRIMARY, fontWeight: '600', fontSize: 14, paddingHorizontal: 4 },
});
