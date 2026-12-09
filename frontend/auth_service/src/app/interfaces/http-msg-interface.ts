export interface RequestResponse<B = any> {
  status: number;
  body: B;
}
export type AuthLoginResponse = LoggedIn | Error | EventMessage;

export interface LoggedIn {
  type: 'logged_in';
  message: string;
}

export type AuthRegistrationResponse = Registered | Error | EventMessage;

export interface Registered {
  type: 'registered';
  message: string;
}
export interface Error {
  type: 'error';
  message: string;
}
export type EventSeverity = 'success' | 'info' | 'warning' | 'error';
export interface EventMessage {
  type: 'event_message';
  severity: EventSeverity;
  message: string;
}
