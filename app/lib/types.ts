// 백엔드 봉투 API 와 공유되는 도메인 타입.

export type AuthResult = {
  id: string;
  token: string;
};

export type Book = {
  id: string;
  title: string;
  pageCount: number;
  createdAt?: string;
  ocr: boolean; // 등록된 책은 항상 true (텍스트 레이어 보유)
};

export type BookLine = {
  id: string;
  page: number;
  lineIdx: number;
  text: string;
  x: number;
  y: number;
  w: number;
  h: number;
  isNoise: boolean;
};

export type ReadingPrefs = {
  startPage?: number | null;
  startLine?: number | null;
  endPage?: number | null;
  endLine?: number | null;
  excludedLineIds?: string[];
  voice?: string | null;
  rate?: number | null;
} | null;

export type BookText = {
  id: string;
  lines: BookLine[];
  prefs: ReadingPrefs;
};

// 봉투 에러 코드 (E_NETWORK 는 클라이언트 전용: fetch 실패 시 발생)
export type ApiErrorCode =
  | 'E_BAD_REQUEST'
  | 'E_UNAUTHORIZED'
  | 'E_NOT_FOUND'
  | 'E_CONFLICT'
  | 'E_NO_TEXT_LAYER'
  | 'E_INTERNAL'
  | 'E_NETWORK';

export class ApiError extends Error {
  code: ApiErrorCode | string;
  constructor(code: ApiErrorCode | string) {
    super(code);
    this.code = code;
    this.name = 'ApiError';
  }
}
