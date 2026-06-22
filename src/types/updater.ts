export type UpdateStatus =
    | 'checking'
    | 'available'
    | 'not-available'
    | 'downloaded'
    | 'error'
    | 'exit';

export interface UpdateInfo {
    version: string;
    notes?: string;
    // downloadURL?: string;
}

export interface UpdateProgress {
    percent: number;
    bytesPerSecond: number;
}