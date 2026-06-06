import { Redirect } from 'expo-router';

import { useAuth } from '@/store/auth';

// 인증 상태에 따라 진입 분기.
export default function Index() {
  const token = useAuth((s) => s.token);
  return <Redirect href={token ? '/(app)/library' : '/(auth)/login'} />;
}
