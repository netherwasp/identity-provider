import { login_request } from '../../../../assets/wasm_package/api_wasm';
import { Component, effect, inject, signal } from '@angular/core';
import { FormGroup, FormBuilder, Validators, ReactiveFormsModule } from '@angular/forms';
import { CommonModule } from '@angular/common';
import { Router } from '@angular/router';
import { MessageModule } from '@openng/optimus-ui/message';
import { IconFieldModule } from '@openng/optimus-ui/iconfield';
import { InputTextModule } from '@openng/optimus-ui/inputtext';
import { InputIconModule } from '@openng/optimus-ui/inputicon';
import { ButtonModule } from '@openng/optimus-ui/button';
import { MatrixRain } from '../../animation/matrix-rain/matrix-rain';
import { PasswordModule } from '@openng/optimus-ui/password';
import { ToastModule } from '@openng/optimus-ui/toast';
import { MessageService } from '@openng/optimus-ui/api';
import {
  AuthLoginResponse,
  AuthRegistrationResponse,
} from '../../../interfaces/http-msg-interface';
import { ApiState } from '../../../services/api-state';
import { toToast } from '../../../utilties/dry-funct';

@Component({
  selector: 'app-login',
  imports: [
    CommonModule,
    ReactiveFormsModule,
    ButtonModule,
    IconFieldModule,
    InputIconModule,
    PasswordModule,
    InputTextModule,
    ToastModule,
    MessageModule,
    MatrixRain,
  ],
  templateUrl: './login.html',
  styleUrl: './login.scss',
  providers: [MessageService],
})
export class Login {
  loginForm: FormGroup;
  invalid_credentials = signal<boolean>(false);

  message_service = inject(MessageService);
  api_state = new ApiState<AuthLoginResponse>();
  constructor(
    private router: Router,
    private fb: FormBuilder,
  ) {
    this.loginForm = this.fb.group({
      username: ['', [Validators.required, Validators.maxLength(64)]],
      password: ['', [Validators.required]],
    });

    effect(() => {
      const res = this.api_state.last();
      if (!res) return;

      if (res.status >= 400) {
        this.message_service.add({
          severity: 'error',
          summary: 'Error',
          detail: res.body.message,
        });
        return;
      }

      switch (res.body.type) {
        case 'logged_in':
          this.message_service.add(toToast(res.body.message, 'success'));
          // request back to /authorize
          break;
        case 'event_message':
          this.message_service.add(toToast(res.body.message, res.body.severity));
          break;
        default:
          break;
      }
    });
  }

  async onLogin() {
    if (this.loginForm.invalid) {
      this.loginForm.markAllAsTouched();
      return;
    }

    if (this.loginForm.valid) {
      const { username, password } = this.loginForm.getRawValue();
      console.log('User Logging In', username);
      this.api_state.call(login_request(JSON.stringify({ username: username.trim(), password })));
    }
  }

  async onSignUp() {
    this.router.navigate(['/register']);
  }
}
