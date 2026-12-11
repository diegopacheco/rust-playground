type FieldErrorProps = { readonly message: string | undefined };

export function FieldError({ message }: FieldErrorProps) {
  if (!message) return null;
  return (
    <p className="field-error" role="alert">
      {message}
    </p>
  );
}
