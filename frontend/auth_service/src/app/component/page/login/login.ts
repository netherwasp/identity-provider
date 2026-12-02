import { authentication_request } from '../../../../assets/wasm_package/api_wasm';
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

@Component({
  selector: 'app-login',
  imports: [
    CommonModule,
    ReactiveFormsModule,
    ButtonModule,
    IconFieldModule,
    InputIconModule,
    InputTextModule,
    MessageModule,
    MatrixRain,
  ],
  templateUrl: './login.html',
  styleUrl: './login.scss',
})
export class Login {
  loginForm: FormGroup;
  password_type = signal<string>('password');

  constructor(
    private router: Router,
    private fb: FormBuilder,
  ) {
    this.loginForm = this.fb.group({
      username: ['', [Validators.required]],
      password: ['', [Validators.required]],
    });
  }

  async onLogin() {
    if (this.loginForm.valid) {
      const { username, password } = this.loginForm.value;
      console.log('User Logging In', username);

      await authentication_request(JSON.stringify({ username: username, password: password }));
    }
  }

  async onSignUp() {
    this.router.navigate(['/register']);
  }

  change_type() {
    if (this.password_type() === 'text') {
      this.password_type.set('password');
    } else {
      this.password_type.set('text');
    }
  }
}
