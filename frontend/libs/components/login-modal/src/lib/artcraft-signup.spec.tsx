import { useState } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ArtCraftSignUp } from "./artcraft-signup";

vi.mock("@storyteller/icons", () => ({ DynamicIcon: () => null }));
vi.mock("@storyteller/ui-button", () => ({
  Button: ({ children, ...props }: any) => <button {...props}>{children}</button>,
}));
vi.mock("@storyteller/ui-input", () => ({
  Input: ({ inputClassName, ...props }: any) => <input {...props} />,
}));

afterEach(() => {
  cleanup();
});

describe("ArtCraftSignUp", () => {
  it("trims username and email on sign-up without altering passwords", () => {
    const onSubmit = vi.fn();
    render(
      <ArtCraftSignUp
        isSignUp={true}
        onSubmit={onSubmit}
        onToggleMode={vi.fn()}
      />,
    );

    fireEvent.change(screen.getByPlaceholderText("Username"), {
      target: { value: "  alice  " },
    });
    fireEvent.change(screen.getByPlaceholderText("you@example.com"), {
      target: { value: "  alice@example.com  " },
    });
    fireEvent.change(screen.getByPlaceholderText("Min. 8 characters"), {
      target: { value: "  secret123  " },
    });
    fireEvent.change(screen.getByPlaceholderText("Re-enter password"), {
      target: { value: "  secret123  " },
    });

    fireEvent.click(screen.getByRole("button", { name: "Sign up" }));

    expect(onSubmit).toHaveBeenCalledExactlyOnceWith(
      "alice",
      "alice@example.com",
      "  secret123  ",
      "  secret123  ",
    );
  });

  it("trims usernameOrEmail on log-in without altering password", () => {
    const onSubmit = vi.fn();
    render(
      <ArtCraftSignUp
        isSignUp={false}
        onSubmit={onSubmit}
        onToggleMode={vi.fn()}
      />,
    );

    fireEvent.change(screen.getByPlaceholderText("you@example.com or username"), {
      target: { value: "  alice@example.com  " },
    });
    fireEvent.change(screen.getByPlaceholderText("Min. 8 characters"), {
      target: { value: "  secret123  " },
    });

    fireEvent.click(screen.getByRole("button", { name: "Log in" }));

    expect(onSubmit).toHaveBeenCalledExactlyOnceWith(
      "alice@example.com",
      "",
      "  secret123  ",
      "",
    );
  });

  it("clears local mismatch error when toggling modes", () => {
    const Harness = () => {
      const [isSignUp, setIsSignUp] = useState(true);
      return (
        <ArtCraftSignUp
          isSignUp={isSignUp}
          onSubmit={vi.fn()}
          onToggleMode={() => setIsSignUp((prev) => !prev)}
        />
      );
    };

    render(<Harness />);

    fireEvent.change(screen.getByPlaceholderText("Username"), {
      target: { value: "alice" },
    });
    fireEvent.change(screen.getByPlaceholderText("you@example.com"), {
      target: { value: "alice@example.com" },
    });
    fireEvent.change(screen.getByPlaceholderText("Min. 8 characters"), {
      target: { value: "password123" },
    });
    fireEvent.change(screen.getByPlaceholderText("Re-enter password"), {
      target: { value: "different123" },
    });

    fireEvent.click(screen.getByRole("button", { name: "Sign up" }));
    expect(screen.getByText("Passwords do not match.")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Log in" }));
    expect(screen.queryByText("Passwords do not match.")).toBeNull();
  });

  it("clears errorMessage on mode toggle and does not re-apply it when isSignUp changes", () => {
    const Harness = () => {
      const [isSignUp, setIsSignUp] = useState(true);
      return (
        <ArtCraftSignUp
          isSignUp={isSignUp}
          errorMessage="email already taken"
          onSubmit={vi.fn()}
          onToggleMode={() => setIsSignUp((prev) => !prev)}
        />
      );
    };

    render(<Harness />);
    expect(screen.getByText("Email already taken")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Log in" }));
    expect(screen.queryByText("Email already taken")).toBeNull();
    expect(screen.getByPlaceholderText("you@example.com or username")).toBeTruthy();
  });
});

