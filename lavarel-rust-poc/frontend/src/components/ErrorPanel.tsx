import { ApiError } from "../http";

type ErrorPanelProps = { readonly error: Error; readonly title?: string };

export function ErrorPanel({ error, title = "Something went wrong" }: ErrorPanelProps) {
  const detail = error instanceof ApiError ? `${error.status}: ${error.message}` : error.message;
  return (
    <div className="panel panel-error" role="alert">
      <strong>{title}</strong>
      <p>{detail}</p>
    </div>
  );
}
