import { API_URL, callApi, readFailure } from "@/lib/api/client";

/** The record the tabs belong to: the kind named as the API names it (`students`) and its id. */
export interface RecordRef {
  segment: "students" | "staff" | "applicants";
  id: string;
}

const FALLBACK = "Something went wrong. Try again.";
export const FILE_MAX_BYTES = 10 * 1024 * 1024;
/** What the picker offers; the server checks the bytes whatever this says. */
export const FILE_ACCEPT =
  ".pdf,.png,.jpg,.jpeg,.gif,.webp,.doc,.docx,.xls,.xlsx,.ppt,.pptx,.txt,.csv";

const root = (ref: RecordRef) => `/v1/records/${ref.segment}/${encodeURIComponent(ref.id)}`;
const json = (body: unknown) => JSON.stringify(body);

async function read<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await callApi(path, init);
  if (!response.ok) throw await readFailure(response, FALLBACK);
  return (await response.json()) as T;
}

export interface Note {
  id: string;
  title: string;
  body: string;
  createdByName: string;
  createdAt: string;
  updatedAt: string;
  canManage: boolean;
}

type TaskStatus = "todo" | "in-progress" | "done";

export interface Task {
  id: string;
  title: string;
  body: string;
  status: TaskStatus;
  dueOn: string | null;
  overdue: boolean;
  assigneeId: string | null;
  assigneeName: string;
  completedAt: string | null;
  createdByName: string;
  createdAt: string;
  canManage: boolean;
}

type MeetingStatus = "scheduled" | "completed" | "cancelled";

export interface Meeting {
  id: string;
  title: string;
  heldOn: string;
  startTime: string;
  endTime: string;
  location: string;
  status: MeetingStatus;
  phase: "upcoming" | "past";
  notes: string;
  attendees: { name: string; role: string }[];
  createdByName: string;
  canManage: boolean;
}

export interface RecordFile {
  id: string;
  name: string;
  contentType: string;
  size: number;
  createdByName: string;
  createdAt: string;
  canManage: boolean;
}

export interface Activity {
  id: string;
  kind: string;
  summary: string;
  details: { changes?: { label: string; from: string; to: string }[] } & Record<string, unknown>;
  actorName: string;
  createdAt: string;
}

export interface Summary {
  notes: number;
  openTasks: number;
  files: number;
  upcomingMeetings: number;
}

export type NoteInput = { title?: string; body?: string };
export type TaskInput = {
  title?: string;
  body?: string;
  status?: TaskStatus;
  dueOn?: string | null;
  assigneeId?: string | null;
};
export type MeetingInput = Partial<
  Pick<
    Meeting,
    "title" | "heldOn" | "startTime" | "endTime" | "location" | "notes" | "status" | "attendees"
  >
>;

export const fetchSummary = (ref: RecordRef) => read<Summary>(`${root(ref)}/summary`);

export const fetchTimeline = (ref: RecordRef, before?: string) =>
  read<{ activity: Activity[]; hasMore: boolean }>(
    `${root(ref)}/timeline?limit=30${before ? `&before=${encodeURIComponent(before)}` : ""}`,
  );

export const fetchNotes = async (ref: RecordRef) =>
  (await read<{ notes: Note[] }>(`${root(ref)}/notes`)).notes;
export const createNote = async (ref: RecordRef, input: NoteInput) =>
  (await read<{ note: Note }>(`${root(ref)}/notes`, { method: "POST", body: json(input) })).note;
export const updateNote = async (ref: RecordRef, id: string, input: NoteInput) =>
  (await read<{ note: Note }>(`${root(ref)}/notes/${id}`, { method: "PATCH", body: json(input) }))
    .note;
export const deleteNote = (ref: RecordRef, id: string) =>
  read<unknown>(`${root(ref)}/notes/${id}`, { method: "DELETE" });

export const fetchTasks = async (ref: RecordRef) =>
  (await read<{ tasks: Task[] }>(`${root(ref)}/tasks`)).tasks;
export const createTask = async (ref: RecordRef, input: TaskInput) =>
  (await read<{ task: Task }>(`${root(ref)}/tasks`, { method: "POST", body: json(input) })).task;
export const updateTask = async (ref: RecordRef, id: string, input: TaskInput) =>
  (await read<{ task: Task }>(`${root(ref)}/tasks/${id}`, { method: "PATCH", body: json(input) }))
    .task;
export const deleteTask = (ref: RecordRef, id: string) =>
  read<unknown>(`${root(ref)}/tasks/${id}`, { method: "DELETE" });

export const fetchMeetings = async (ref: RecordRef) =>
  (await read<{ meetings: Meeting[] }>(`${root(ref)}/meetings`)).meetings;
export const createMeeting = async (ref: RecordRef, input: MeetingInput) =>
  (await read<{ meeting: Meeting }>(`${root(ref)}/meetings`, { method: "POST", body: json(input) }))
    .meeting;
export const updateMeeting = async (ref: RecordRef, id: string, input: MeetingInput) =>
  (
    await read<{ meeting: Meeting }>(`${root(ref)}/meetings/${id}`, {
      method: "PATCH",
      body: json(input),
    })
  ).meeting;
export const deleteMeeting = (ref: RecordRef, id: string) =>
  read<unknown>(`${root(ref)}/meetings/${id}`, { method: "DELETE" });

export const fetchFiles = async (ref: RecordRef) =>
  (await read<{ files: RecordFile[] }>(`${root(ref)}/files`)).files;
export const deleteFile = (ref: RecordRef, id: string) =>
  read<unknown>(`${root(ref)}/files/${id}`, { method: "DELETE" });

/** Sends a file as the body of the request, as raw bytes; the server decides what it is. */
export async function uploadFile(
  ref: RecordRef,
  file: File,
  signal?: AbortSignal,
): Promise<RecordFile> {
  const response = await callApi(`${root(ref)}/files?name=${encodeURIComponent(file.name)}`, {
    method: "POST",
    body: file,
    signal,
    headers: { "content-type": "application/octet-stream" },
  });
  if (!response.ok) throw await readFailure(response, "The file could not be uploaded.");
  return ((await response.json()) as { file: RecordFile }).file;
}

/** Where a file is downloaded from. The API checks who is asking and sends it as an attachment. */
export const fileUrl = (ref: RecordRef, id: string) =>
  `${API_URL}${root(ref)}/files/${id}/download`;

/** The people on the team a task can be given to. */
export async function fetchTeam(): Promise<{ id: string; name: string }[]> {
  const body = await read<{ members: { id: string; name: string }[] }>("/v1/workspace/members");
  return body.members.map(({ id, name }) => ({ id, name }));
}
