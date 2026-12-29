import { useRef, useState, type ComponentProps } from "react";
import { Button } from "./Button";
import { TooltipTrigger } from "./TooltipTrigger";
import styles from "./TruncatedButton.module.scss";

/**
 * Button that shows a full-text tooltip only when the label is ellipsized.
 * The button is a flex container; ellipsis applies to the inner text span.
 * Truncation is measured on hover/focus because fonts may not be loaded at mount.
 */
export function TruncatedButton({ label, ...props }: ComponentProps<typeof Button> & { label: string }) {
  const element = useRef<HTMLSpanElement>(null);
  const [truncated, setTruncated] = useState(false);
  const measure = () => {
    const text = element.current;
    if (text) setTruncated(text.scrollWidth > text.clientWidth);
  };
  const button = <Button {...props} onPointerEnter={measure} onFocus={measure}>
    <span ref={element} className={styles.label}>{label}</span>
  </Button>;
  return truncated ? <TooltipTrigger label={label}>{button}</TooltipTrigger> : button;
}
