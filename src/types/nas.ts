/** Disk of the NAS, whose id is the first segment of a path. */
export interface VolumeName {
  id: string;
  name: string;
}

export interface ReadableFolder {
  disk: string | null;
  path: string;
}
