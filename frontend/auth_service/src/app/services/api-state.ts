import { Injectable, signal } from '@angular/core';
import { RequestResponse } from '../interfaces/http-msg-interface';

export class ApiState<B extends { type: string }> {
  readonly last = signal<RequestResponse<B> | null>(null);

  async call(fn: () => Promise<RequestResponse>): Promise<RequestResponse<B>> {
    const res = (await fn()) as RequestResponse<B>;
    this.last.set(res);
    return res;
  }

  reset() {
    this.last.set(null);
  }
}
