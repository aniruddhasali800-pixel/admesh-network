import { CopyButton } from "./copy-button";

export function CodeBlock({
  title,
  code,
}: {
  title: string;
  code: string;
}) {
  return (
    <div className="pub-code-wrap">
      <div className="pub-code-head">
        <span>{title}</span>
        <CopyButton value={code} />
      </div>
      <pre className="pub-code-pre">
        <code>{code}</code>
      </pre>
    </div>
  );
}
