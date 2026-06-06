// 테스트 목업 도메인 데이터.
import type { Book, BookLine, BookText, ReadingPrefs } from '@/lib/types';

export const mockBook: Book = {
  id: 'book-1',
  title: '어린 왕자',
  pageCount: 42,
  createdAt: '2026-06-01T00:00:00Z',
  ocr: true,
};

export const mockLines: BookLine[] = [
  { id: 'l0', page: 1, lineIdx: 0, text: '첫 번째 줄입니다.', x: 0, y: 0, w: 100, h: 12, isNoise: false },
  { id: 'l1', page: 1, lineIdx: 1, text: '두 번째 줄입니다.', x: 0, y: 14, w: 100, h: 12, isNoise: false },
  { id: 'l2', page: 1, lineIdx: 2, text: '- 1 -', x: 0, y: 28, w: 20, h: 12, isNoise: true },
];

export const mockPrefs: ReadingPrefs = {
  startPage: 1,
  startLine: 0,
  endPage: 1,
  endLine: 1,
  excludedLineIds: ['l2'],
  voice: 'ko-KR-1',
  rate: 1.2,
};

export const mockBookText: BookText = {
  id: 'book-1',
  lines: mockLines,
  prefs: mockPrefs,
};
