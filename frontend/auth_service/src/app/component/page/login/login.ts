import { login_request } from '../../../../assets/wasm_package/api_wasm';
import { Component, signal } from '@angular/core';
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
    MessageModule,
    MatrixRain,
  ],
  templateUrl: './login.html',
  styleUrl: './login.scss',
})
export class Login {
  loginForm: FormGroup;
  invalid_credentials = signal<boolean>(false);

  constructor(
    private router: Router,
    private fb: FormBuilder,
  ) {
    this.loginForm = this.fb.group({
      username: ['', [Validators.required, Validators.maxLength(64)]],
      password: ['', [Validators.required]],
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
      await login_request(JSON.stringify({ username: username.trim(), password }));
    }
  }

  async onSignUp() {
    this.router.navigate(['/register']);
  }
}
