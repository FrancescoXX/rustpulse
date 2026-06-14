export default function ErrorState({
  message = "Could not load this data right now.",
}: {
  message?: string;
}) {
  return (
    <div className="card card-pad border-amber-200 bg-amber-50 text-sm text-amber-800">
      <div className="font-medium">Data unavailable</div>
      <p className="mt-1 text-amber-700">{message}</p>
      <p className="mt-2 text-xs text-amber-600">
        The API may be starting up or unreachable. Try refreshing in a moment.
      </p>
    </div>
  );
}
