import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Button } from "./button";

describe("Button", () => {
  it("渲染可访问按钮", () => {
    render(<Button>开始处理</Button>);
    expect(screen.getByRole("button", { name: "开始处理" })).toBeInTheDocument();
  });
});
