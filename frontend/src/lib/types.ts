export interface ApiErrorBody {
  error: { code: string; message: string; request_id?: string | null };
}
export interface ApiHealth { status: string; service: string }
