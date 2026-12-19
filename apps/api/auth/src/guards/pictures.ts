/**
 * Where a person's pictures are kept, and which addresses count as theirs. A picture is stored
 * under a folder named for the person, so the address of one that belongs to somebody else, or to
 * nobody, is not accepted for them.
 */

export const pictureFolder = (userId: string): string => `users/${userId}/avatar`;

/**
 * The address a stored file is read from. Supabase serves its buckets from a project address, and
 * anything else (an S3-compatible store) from the endpoint itself. The same rule as the
 * earlier API, so the code that stores a file and the code that decides whether an address is ours agree.
 */
export function publicUrlOf(s3: { endpoint: string; bucket: string }, key: string): string {
  const match = s3.endpoint.match(/https?:\/\/([^.]+)\.storage\.supabase\.co/);
  if (match) return `https://${match[1]}.supabase.co/storage/v1/object/public/${s3.bucket}/${key}`;
  return `${s3.endpoint}/${s3.bucket}/${key}`;
}

/**
 * Whether `url` is the address of a picture stored for this person. `addressOf` turns a stored
 * key into an address; the folder is compared as a whole path, so `users/u1/avatar-evil` and
 * `users/u10/avatar` do not pass for `users/u1/avatar`.
 */
export function isOwnPicture(
  url: string,
  userId: string,
  addressOf: (key: string) => string,
): boolean {
  const base = `${addressOf(pictureFolder(userId))}/`;
  if (!url.startsWith(base)) return false;
  const rest = url.slice(base.length);
  return /^[A-Za-z0-9-]+\.(?:png|jpg|webp)$/.test(rest);
}
