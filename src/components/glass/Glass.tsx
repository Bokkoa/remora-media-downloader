import type { ElementType, HTMLAttributes, ReactNode } from "react";

interface GlassProps extends HTMLAttributes<HTMLElement> {
  /** The element to render. Defaults to a section. */
  as?: ElementType;
  children: ReactNode;
}

/** A glass panel. The look lives in `.glass-panel` (src/styles/index.css). */
export function Glass({ as: Tag = "section", className = "", children, ...rest }: GlassProps) {
  return (
    <Tag className={`glass-panel p-5 ${className}`.trim()} {...rest}>
      {children}
    </Tag>
  );
}
