import {
  cloneElement,
  isValidElement,
  type MouseEventHandler,
  type ReactNode,
} from "react";

export const DragHandle = ({ children }: { children: ReactNode }) => (
  <>{children}</>
);
DragHandle.displayName = "ModalDragHandle";

export function attachDragHandler(
  children: ReactNode,
  onMouseDown: MouseEventHandler<HTMLDivElement>,
) {
  let attached = false;
  function attach(child: ReactNode): ReactNode {
    if (attached || !isValidElement<{ children: ReactNode }>(child))
      return child;
    const type = child.type as { displayName?: string };
    if (
      child.type !== DragHandle &&
      type.displayName !== DragHandle.displayName
    )
      return child;

    attached = true;
    return cloneElement(
      child,
      {},
      <div
        role="presentation"
        style={{ cursor: "move", userSelect: "none" }}
        onMouseDown={onMouseDown}
      >
        {child.props.children}
      </div>,
    );
  }

  return Array.isArray(children) ? children.map(attach) : attach(children);
}
