/** What every vendor is told about the change to make. */
export function editBrief(instruction: string): string[] {
  return [
    `The change: ${instruction}`,
    "Keep everything else exactly as it is in the picture: layout, objects, colors, every text, and aspect ratio.",
  ];
}
