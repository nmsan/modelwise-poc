export function toggledValue(values: string[], value: string): string[] {
    return values.includes(value)
        ? values.filter((kept) => kept !== value)
        : [...values, value];
}
