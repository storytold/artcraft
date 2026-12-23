import { fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { expect, it, vi } from "vitest";
import { Modal } from "./modal";

function drag(label: string) {
  fireEvent.mouseDown(screen.getByText(label), { clientX: 50, clientY: 50 });
  fireEvent.mouseMove(window, { clientX: 80, clientY: 70 });
  fireEvent.mouseUp(window);
}

it("moves a dialog by its only child handle", () => {
  render(
    <Modal
      isOpen
      draggable
      initialPosition={{ x: 10, y: 10 }}
      onClose={vi.fn()}
    >
      <Modal.DragHandle>Move dialog</Modal.DragHandle>
    </Modal>,
  );
  const dialog = screen.getByRole("dialog");
  drag("Move dialog");
  expect(dialog.style.left).toBe("40px");
  expect(dialog.style.top).toBe("30px");
});

it("starts a drag only from the first handle among siblings", () => {
  const CustomHandle = ({ children }: { children: ReactNode }) => (
    <header>{children}</header>
  );
  CustomHandle.displayName = "ModalDragHandle";
  render(
    <Modal
      isOpen
      draggable
      initialPosition={{ x: 10, y: 10 }}
      onClose={vi.fn()}
    >
      <p key="body">Body</p>
      <CustomHandle key="first">First handle</CustomHandle>
      <Modal.DragHandle key="second">Second handle</Modal.DragHandle>
    </Modal>,
  );
  const dialog = screen.getByRole("dialog");
  drag("Body");
  drag("Second handle");
  expect(dialog.style.left).toBe("10px");
  drag("First handle");
  expect(dialog.style.left).toBe("40px");
});
