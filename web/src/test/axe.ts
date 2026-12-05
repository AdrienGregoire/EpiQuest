import axe from "axe-core";

export async function a11yViolations(container: Element): Promise<string[]> {
  const results = await axe.run(container, {
    rules: { "color-contrast": { enabled: false } },
  });

  return results.violations.map((v) => `${v.id}: ${v.help} (${v.nodes.length} node(s))`);
}
