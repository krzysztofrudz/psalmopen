export function screenRefresh() {
  let request = 0;
  return {
    invalidate() { request++; },
    begin() {
      const token = ++request;
      return () => token === request;
    },
  };
}
